use super::super::chessboard::notation::indexes_to_algebraic_move;
use super::super::chessboard::piece::PieceType;
use super::super::chessboard::piece_move::Move;
use super::super::chessboard::piece_move::MoveType;
use super::super::chessboard::state::State;
use super::transposition_table::{
    TranspositionTable, TranspositionTableNode, TranspositionTableNodeType,
};

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Instant;

const DEFAULT_PLAYER_START_TIME: u64 = 30_000 * 60; // 30 mins
const DEFAULT_MAX_MOVES: u64 = 45;
const DEFAULT_MAX_MOVES_AFTER_LIMIT: u64 = 20;
const MIN_SEARCH_BOUND: i16 = -31_000;
const MAX_SEARCH_BOUND: i16 = 31_000;
const CHECKMATE_SCORE: i16 = 25_000;
const MAX_HISTORICAL_CUTOFF_SCORE: i16 = 30_000;
const MAX_DEPTH: usize = 128;
const MAX_PV_LEN: usize = (MAX_DEPTH + 1) * (MAX_DEPTH + 1);
const QUIESCENCE_MARGIN: i16 = 200;
const REVERSE_FUTILITY_MARGIN: i16 = 100;
const REVERSE_FUTILITY_MAX_REMAINING_DEPTH: u8 = 6;
const NULL_MOVE_PRUNING_MAX_DEPTH: u8 = 3;
const LATE_MOVE_MIN_INDEX: u8 = 4;
const LATE_MOVE_MIN_REMAINING_DEPTH: u8 = 3;
const LATE_MOVE_DEPTH_REDUCE: u8 = 1;

/// Represents a coordinator for searching for a best move in a certain state
#[derive(Clone, Debug)]
pub struct Search {
    wtime: u64,
    btime: u64,
    winc: u64,
    binc: u64,
    movetime: u64,
    movestogo: u64,
    depth: u8,
    infinite: bool,

    move_overhead: u64,

    white_side: bool,
    max_time: u64,
    nodes_searched: u64,
    timer: Instant,
    pv: [Move; MAX_PV_LEN],
    pv_len: [usize; MAX_DEPTH],
    last_pv: [Move; MAX_DEPTH],
    last_pv_len: usize,

    killer_moves: [Move; MAX_DEPTH * 2],
    historical_cutoff_scores: [i16; 8192],
}

impl Search {
    /// Creates a new search instance
    pub fn new(move_overhead: u64) -> Self {
        Search {
            wtime: 0,
            btime: 0,
            winc: 0,
            binc: 0,
            movetime: 0,
            movestogo: 0,
            depth: u8::MAX,
            infinite: false,

            move_overhead,

            white_side: true,
            max_time: 0,
            nodes_searched: 0,
            timer: Instant::now(),
            pv: [Move::empty(); MAX_PV_LEN],
            pv_len: [0; MAX_DEPTH],
            last_pv: [Move::empty(); MAX_DEPTH],
            last_pv_len: 0,

            killer_moves: [Move::empty(); MAX_DEPTH * 2],
            historical_cutoff_scores: [0; 8192],
        }
    }

    /// Resets the input parameters to their initial state
    pub fn reset_params(&mut self) {
        self.wtime = 0;
        self.btime = 0;
        self.winc = 0;
        self.binc = 0;
        self.movetime = 0;
        self.movestogo = 0;
        self.depth = u8::MAX;
        self.infinite = false;
    }

    /// Sets wtime input parameter
    pub fn set_wtime(&mut self, wtime: u64) {
        self.wtime = wtime;
    }

    /// Sets btime input parameter
    pub fn set_btime(&mut self, btime: u64) {
        self.btime = btime;
    }

    /// Sets winc input parameter
    pub fn set_winc(&mut self, winc: u64) {
        self.winc = winc;
    }

    /// Sets binc input parameter
    pub fn set_binc(&mut self, binc: u64) {
        self.binc = binc;
    }

    /// Sets movetime input parameter
    pub fn set_movetime(&mut self, movetime: u64) {
        self.movetime = movetime;
    }

    /// Sets movestogo input parameter
    pub fn set_movestogo(&mut self, movestogo: u64) {
        self.movestogo = movestogo;
    }

    /// Sets depth input parameter
    pub fn set_depth(&mut self, depth: u8) {
        self.depth = depth;
    }

    /// Sets infinite input parameter
    pub fn set_infinite(&mut self, infinite: bool) {
        self.infinite = infinite;
    }

    /// Sets the move overhead
    pub fn set_move_overhead(&mut self, move_overhead: u64) {
        self.move_overhead = move_overhead;
    }

    /// Checks if the max time has been exceeded
    pub fn time_passed(&self) -> bool {
        self.timer.elapsed().as_millis() > u128::from(self.max_time)
    }
}

impl Search {
    /// Searches for the best move in a specific state
    pub fn search(
        &mut self,
        state: &mut State,
        transposition_table: &TranspositionTable,
        report: bool,
        stop_flag: &AtomicBool,
    ) -> Option<Move> {
        // To keep things simple, it sets a max depth even if search is infinite. It's high enough
        // and makes it look like it's infinite.
        let max_depth = if self.infinite || self.depth > MAX_DEPTH as u8 {
            MAX_DEPTH as u8
        } else {
            self.depth
        };

        let mut max_time = if self.movetime > 0 {
            // If a specific move time is provided, it uses that
            self.movetime
        } else if self.infinite || self.depth < u8::MAX {
            // If the search is infinite, then there is no time limit
            u64::MAX
        } else {
            let total_moves = u64::from(state.full_move_number());
            let remaining_moves = if self.movestogo > 0 {
                self.movestogo
            } else if total_moves < DEFAULT_MAX_MOVES {
                (DEFAULT_MAX_MOVES - total_moves).max(DEFAULT_MAX_MOVES_AFTER_LIMIT)
            } else {
                DEFAULT_MAX_MOVES_AFTER_LIMIT
            };

            // If remaining time is provided for the current player, it use thats to determine
            // a move time budget, otherwise use a default one
            let time = if state.white_playing() && self.wtime == 0 {
                DEFAULT_PLAYER_START_TIME / DEFAULT_MAX_MOVES
            } else if state.white_playing() && self.wtime > 0 {
                (self.wtime + self.winc) / remaining_moves
            } else if !state.white_playing() && self.btime == 0 {
                DEFAULT_PLAYER_START_TIME / DEFAULT_MAX_MOVES
            } else {
                (self.btime + self.binc) / remaining_moves
            };

            // Budget half the time in the first moves
            if total_moves <= 10 { time / 2 } else { time }
        };
        max_time = if max_time > self.move_overhead {
            (max_time - self.move_overhead).max(10)
        } else {
            10
        };

        let mut best_move = Move::empty();

        self.white_side = state.white_playing();
        self.max_time = max_time;
        self.nodes_searched = 0;
        self.timer = Instant::now();
        self.pv = [Move::empty(); MAX_PV_LEN];
        self.pv_len = [0; MAX_DEPTH];
        self.last_pv = [Move::empty(); MAX_DEPTH];
        self.last_pv_len = 0;

        // Reset killer moves
        self.killer_moves = [Move::empty(); MAX_DEPTH * 2];

        // Reset historical cutoff scores
        for score in &mut self.historical_cutoff_scores {
            *score >>= 1;
        }

        // Uses iterative deepening to find the best move per depth.
        // If the search operations is stopped, it returns the best move already found.
        for depth in 1..=max_depth {
            let loop_timer = Instant::now();

            // The internal search operation using negamax
            let (score, stop) = self.search_internal(
                state,
                transposition_table,
                stop_flag,
                0,
                depth,
                false,
                1,
                MIN_SEARCH_BOUND,
                MAX_SEARCH_BOUND,
            );

            if stop {
                break;
            }

            // Debugging info to evaluate performance and credibility
            let elapsed = self.timer.elapsed();
            let nps = if elapsed.as_millis() == 0 {
                0_u128
            } else {
                (u128::from(self.nodes_searched) * 1000) / elapsed.as_millis()
            };

            // Keeps the last pv
            for i in 0..self.pv_len[0] {
                self.last_pv[i] = self.pv[i];
            }
            self.last_pv_len = self.pv_len[0];

            if report {
                let pv_str = self
                    .last_pv
                    .iter()
                    .take(self.pv_len[0])
                    .map(|player_move| {
                        indexes_to_algebraic_move(
                            player_move.origin_square(),
                            player_move.destination_square(),
                            player_move.is_promotion(),
                            player_move.promotion_piece_type(),
                        )
                        .unwrap()
                    })
                    .collect::<Vec<String>>()
                    .join(" ");

                if score >= CHECKMATE_SCORE - 1000 {
                    println!(
                        "info depth {depth} score mate {} nodes {} time {:?} nps {} pv {}",
                        (self.pv_len[0] + 1).div_ceil(2),
                        self.nodes_searched,
                        elapsed.as_millis(),
                        nps,
                        pv_str
                    );
                } else if score <= -CHECKMATE_SCORE + 1000 {
                    println!(
                        "info depth {depth} score mate -{} nodes {} time {:?} nps {} pv {}",
                        self.pv_len[0].div_ceil(2),
                        self.nodes_searched,
                        elapsed.as_millis(),
                        nps,
                        pv_str
                    );
                } else {
                    println!(
                        "info depth {depth} score cp {} nodes {} time {:?} nps {} pv {}",
                        score,
                        self.nodes_searched,
                        elapsed.as_millis(),
                        nps,
                        pv_str
                    );
                }
            }

            // If the search operation is stopped or the time limit has been reached, it
            // returns the best move already found
            if stop || self.time_passed() {
                break;
            }

            best_move = self.pv[0];

            // The next iteration is expected to take more than the available time, so the loop stops
            if (u128::from(self.max_time) - elapsed.as_millis()) <= loop_timer.elapsed().as_millis()
            {
                break;
            }
        }

        if best_move == Move::empty() {
            return None;
        }

        Some(best_move)
    }

    fn search_internal(
        &mut self,
        state: &mut State,
        transposition_table: &TranspositionTable,
        stop_flag: &AtomicBool,
        depth: u8,
        max_depth: u8,
        allow_null_move: bool,
        maximizing_player: i16,
        a: i16,
        b: i16,
    ) -> (i16, bool) {
        self.pv_len[depth as usize] = 0;

        // Every 4096 nodes, we check if there is a command to stop or time limit has been reached.
        // In that case, the whole search process ends and returns the best move
        // already discovered
        self.nodes_searched += 1;
        if self.nodes_searched.is_multiple_of(4096)
            && (stop_flag.load(Ordering::Relaxed) || self.time_passed())
        {
            return (0, true);
        }

        if depth > 0 && state.is_repeated() {
            return (0, false);
        }

        let is_king_attacked = state.is_king_attacked();

        // Transposition table cutoff test
        let exceeded_half_clock_limit = depth > 0 && state.half_move_clock() >= 100;
        let mut hash_move = Move::empty();
        if !exceeded_half_clock_limit {
            let existing_search_node = transposition_table.find(state.zobrist_hash());
            if let Some(node) = existing_search_node {
                hash_move = node.best_move;
                if depth > 0 && (max_depth - depth) <= node.depth {
                    let node_score = if node.score >= CHECKMATE_SCORE - 1000 {
                        node.score - i16::from(depth)
                    } else if node.score <= -CHECKMATE_SCORE + 1000 {
                        node.score + i16::from(depth)
                    } else {
                        node.score
                    };

                    let is_match = node.node_type == TranspositionTableNodeType::Exact
                        || (node.node_type == TranspositionTableNodeType::LowerBound
                            && node_score >= b)
                        || (node.node_type == TranspositionTableNodeType::UpperBound
                            && node_score <= a);

                    if is_match {
                        return (node_score, false);
                    }
                }
            }
        }

        // Reverse futility test
        if (max_depth - depth) <= REVERSE_FUTILITY_MAX_REMAINING_DEPTH
            && depth > 0
            && !exceeded_half_clock_limit
            && a > -CHECKMATE_SCORE + 1000
            && a < CHECKMATE_SCORE - 1000
            && b > -CHECKMATE_SCORE + 1000
            && b < CHECKMATE_SCORE - 1000
        {
            let pat_score = state.evaluate(self.white_side) * maximizing_player;
            let margin = i16::from(max_depth - depth) * REVERSE_FUTILITY_MARGIN;
            if pat_score - margin >= b && !is_king_attacked {
                return (pat_score - margin, false);
            }
        }

        // Null move pruning
        if depth > 0
            && allow_null_move
            && max_depth - depth > NULL_MOVE_PRUNING_MAX_DEPTH + 1
            && b < CHECKMATE_SCORE - 1000
            && b > -CHECKMATE_SCORE + 1000
            && state.evaluate(self.white_side) * maximizing_player >= b
            && !state.has_only_king_and_pawns()
            && !is_king_attacked
        {
            let move_application = state.apply_null_move();
            let (score, stop) = self.search_internal(
                state,
                transposition_table,
                stop_flag,
                depth + 1,
                max_depth - NULL_MOVE_PRUNING_MAX_DEPTH,
                false,
                -maximizing_player,
                -b,
                -b + 1,
            );

            state.unapply_null_move(move_application);

            if stop {
                return (0, true);
            }

            if -score >= b {
                return (b, false);
            }
        }

        // Generates the available moves
        let mut moves = [Move::empty(); 256];
        let mut move_scores = [0_i16; 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut value = MIN_SEARCH_BOUND;
        let mut best_move: Move = Move::empty();
        let mut new_a = a;
        let mut best_move_lookup = true;
        let mut total_legal_moves = 0;

        // Scores the provided moves
        self.score_moves(
            state,
            &moves,
            total_moves,
            &mut move_scores,
            depth as usize,
            hash_move,
            self.killer_moves[depth as usize * 2],
            self.killer_moves[depth as usize * 2 + 1],
        );

        for i in 0..total_moves {
            // Switch the current move with the one with the best score. This helps
            // prune unnecessary moves early on.
            if best_move_lookup {
                switch_with_best_move(&mut moves, total_moves, &mut move_scores, i);
                if move_scores[i] == i16::MAX {
                    best_move_lookup = false;
                }
            }

            // Pseudolegal move check
            let move_application = state.apply_move(moves[i]);
            if !state.is_legal() {
                state.unapply_move(move_application);
                continue;
            }

            if exceeded_half_clock_limit {
                state.unapply_move(move_application);
                return (0, false);
            }

            total_legal_moves += 1;

            let mut score = 0_i16;
            let mut stop = false;
            let reduced_max_depth = if total_legal_moves >= LATE_MOVE_MIN_INDEX
                && max_depth - depth >= LATE_MOVE_MIN_REMAINING_DEPTH
                && move_scores[i] >= i16::MAX - MAX_HISTORICAL_CUTOFF_SCORE
                && !is_king_attacked
                && !state.is_king_attacked()
            {
                max_depth - LATE_MOVE_DEPTH_REDUCE
            } else {
                max_depth
            };

            // Principal variation search
            if total_legal_moves > 1 {
                (score, stop) = if depth == max_depth - 1 {
                    self.evaluate_captures(
                        state,
                        stop_flag,
                        depth + 1,
                        -maximizing_player,
                        -new_a - 1,
                        -new_a,
                    )
                } else {
                    self.search_internal(
                        state,
                        transposition_table,
                        stop_flag,
                        depth + 1,
                        reduced_max_depth,
                        true,
                        -maximizing_player,
                        -new_a - 1,
                        -new_a,
                    )
                };

                if stop {
                    state.unapply_move(move_application);
                    return (0, true);
                }
            }

            // Normal window search
            if total_legal_moves <= 1 || -score > new_a {
                (score, stop) = if depth == max_depth - 1 {
                    self.evaluate_captures(
                        state,
                        stop_flag,
                        depth + 1,
                        -maximizing_player,
                        -b,
                        -new_a,
                    )
                } else {
                    self.search_internal(
                        state,
                        transposition_table,
                        stop_flag,
                        depth + 1,
                        max_depth,
                        true,
                        -maximizing_player,
                        -b,
                        -new_a,
                    )
                };
            }

            state.unapply_move(move_application);

            if stop {
                return (0, true);
            }

            if -score > value {
                value = -score;
            }

            if value > new_a {
                new_a = value;
                best_move = moves[i];

                // Calculates the principal variation for the current depth
                let pv_index = depth as usize * MAX_DEPTH;
                let pv_index_next = (depth + 1) as usize * MAX_DEPTH;

                self.pv[pv_index] = moves[i];
                self.pv_len[depth as usize] = self.pv_len[(depth + 1) as usize] + 1;
                for j in 0..self.pv_len[(depth + 1) as usize] {
                    self.pv[pv_index + 1 + j] = self.pv[pv_index_next + j];
                }
            }

            if new_a >= b {
                if !moves[i].is_capture() && !moves[i].is_promotion() {
                    if self.killer_moves[depth as usize * 2] != best_move {
                        self.killer_moves[depth as usize * 2 + 1] =
                            self.killer_moves[depth as usize * 2];
                    }

                    self.killer_moves[depth as usize * 2] = best_move;

                    let history_index = usize::from(state.white_playing()) * 4096
                        + usize::from(moves[i].origin_square()) * 64
                        + usize::from(moves[i].destination_square());
                    self.historical_cutoff_scores[history_index] += i16::from(max_depth - depth);
                    if self.historical_cutoff_scores[history_index] >= MAX_HISTORICAL_CUTOFF_SCORE {
                        self.historical_cutoff_scores[history_index] = MAX_HISTORICAL_CUTOFF_SCORE;
                    }
                }

                break;
            }
        }

        // If no valid moves are found, it means that the current position
        // is an end game (either stalemate or checkmate)
        if total_legal_moves == 0 {
            if is_king_attacked {
                if state.white_playing() == self.white_side {
                    return (
                        maximizing_player * -(CHECKMATE_SCORE - i16::from(depth)),
                        false,
                    );
                }

                return (
                    maximizing_player * (CHECKMATE_SCORE - i16::from(depth)),
                    false,
                );
            }

            return (0, false);
        }

        // Store the position's best move in the transposition table, for later searches
        transposition_table.insert(TranspositionTableNode {
            age: transposition_table.current_age(),
            depth: max_depth - depth,
            node_type: if value <= a {
                TranspositionTableNodeType::UpperBound
            } else if value >= b {
                TranspositionTableNodeType::LowerBound
            } else {
                TranspositionTableNodeType::Exact
            },
            best_move,
            score: if value >= CHECKMATE_SCORE - 1000 {
                value + i16::from(depth)
            } else if value <= -CHECKMATE_SCORE + 1000 {
                value - i16::from(depth)
            } else {
                value
            },
            state_zobrist_hash: state.zobrist_hash(),
        });

        (value, false)
    }

    /// Evaluates only captures (quiescence)
    fn evaluate_captures(
        &mut self,
        state: &mut State,
        stop_flag: &AtomicBool,
        depth: u8,
        maximizing_player: i16,
        a: i16,
        b: i16,
    ) -> (i16, bool) {
        // Every 4096 nodes, we check if there is a command to stop or time limit has been reached.
        // In that case, the whole search process ends and returns the best move
        // already discovered
        self.nodes_searched += 1;
        if self.nodes_searched.is_multiple_of(4096)
            && (stop_flag.load(Ordering::Relaxed) || self.time_passed())
        {
            return (0, true);
        }

        let pat_score = maximizing_player * state.evaluate(self.white_side);
        let mut value = pat_score;
        let mut new_a = if value > a { value } else { a };

        if new_a >= b {
            return (value, false);
        }

        // Generates the available moves
        let mut moves = [Move::empty(); 256];
        let mut move_scores = [0_i16; 256];
        let total_moves = state.calculate_moves(&mut moves, true);

        // Scores the provided moves
        self.score_moves(
            state,
            &moves,
            total_moves,
            &mut move_scores,
            depth as usize,
            Move::empty(),
            Move::empty(),
            Move::empty(),
        );

        for i in 0..total_moves {
            // Switch the current move with the one with the best score. This helps
            // prune unnecessary moves early on.
            switch_with_best_move(&mut moves, total_moves, &mut move_scores, i);

            // Calculate a predicted score and if it doesn't exceed alpha (with a margin),
            // it doesn't make sense to look at it further.
            let predicted_score = if moves[i].is_promotion() {
                moves[i].promotion_piece_type().points()
                    - state.square(moves[i].origin_square() as usize).points()
                    + state
                        .square(moves[i].destination_square() as usize)
                        .points()
            } else if moves[i].move_type() == MoveType::EnPassantCapture {
                PieceType::Pawn.points()
            } else {
                state
                    .square(moves[i].destination_square() as usize)
                    .points()
            };

            if pat_score + predicted_score + QUIESCENCE_MARGIN < a {
                continue;
            }

            // Pseudolegal move check
            let move_application = state.apply_move(moves[i]);
            if !state.is_legal() {
                state.unapply_move(move_application);
                continue;
            }

            let (score, stop) =
                self.evaluate_captures(state, stop_flag, depth + 1, -maximizing_player, -b, -new_a);

            state.unapply_move(move_application);

            if stop {
                return (0, true);
            }

            if -score > value {
                value = -score;
            }

            if value > new_a {
                new_a = value;
            }

            if new_a >= b {
                break;
            }
        }

        (value, false)
    }

    /// Scores the provided moves
    fn score_moves(
        &self,
        state: &State,
        moves: &[Move; 256],
        total_moves: usize,
        move_scores: &mut [i16; 256],
        depth: usize,
        hash_move: Move,
        killer_move_1: Move,
        killer_move_2: Move,
    ) {
        for (i, player_move) in moves.iter().take(total_moves).enumerate() {
            move_scores[i] = if depth < self.last_pv_len && *player_move == self.last_pv[depth] {
                i16::MIN
            } else if *player_move == hash_move {
                i16::MIN + 1
            } else if player_move.is_capture() && player_move.is_promotion() {
                -30_000 - player_move.promotion_piece_type().points()
            } else if player_move.move_type() == MoveType::EnPassantCapture {
                -20_000
            } else if player_move.is_capture() {
                -20_000 + state.square(player_move.origin_square() as usize).points()
                    - state
                        .square(player_move.destination_square() as usize)
                        .points()
            } else if player_move.is_promotion() {
                -10_000 - player_move.promotion_piece_type().points()
            } else if *player_move == killer_move_1 || *player_move == killer_move_2 {
                100
            } else {
                let history_index = usize::from(state.white_playing()) * 4096
                    + usize::from(player_move.origin_square()) * 64
                    + usize::from(player_move.destination_square());

                i16::MAX - self.historical_cutoff_scores[history_index]
            };
        }
    }
}

/// Switches the current move with the best one from the rest of the array
fn switch_with_best_move(
    moves: &mut [Move; 256],
    total_moves: usize,
    move_scores: &mut [i16; 256],
    i: usize,
) {
    let mut best: usize = i;

    for j in (i + 1)..total_moves {
        if move_scores[j] < move_scores[best] {
            best = j;
        }
    }

    moves.swap(i, best);
    move_scores.swap(i, best);
}
