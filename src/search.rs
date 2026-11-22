use crate::chessboard::notation::indexes_to_algebraic_move;

use super::chessboard::piece_move::Move;
use super::chessboard::piece_move::MoveType;
use super::chessboard::state::State;

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Instant;

const BUDGETED_MOVE_TIME: u64 = 30_000;
const MIN_SEARCH_BOUND: i16 = -31_000;
const MAX_SEARCH_BOUND: i16 = 31_000;
const CHECKMATE_SCORE: i16 = 25_000;
const MAX_DEPTH: usize = 128;
const MAX_PV_LEN: usize = (MAX_DEPTH + 1) * (MAX_DEPTH + 1);

/// Configuration for the search operation
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct SearchConfig {
    pub wtime: u64,
    pub btime: u64,
    pub movetime: u64,
    pub depth: u8,
    pub infinite: bool,
}

/// Represents the current state of the search operation
struct SearchInternalState {
    pub white_side: bool,
    pub max_depth: u8,
    pub max_time: u64,
    pub nodes_searched: u64,
    pub timer: Instant,
    pub pv: [Move; MAX_PV_LEN],
    pub pv_len: [usize; MAX_DEPTH],
    pub last_pv: [Move; MAX_DEPTH],
    pub last_pv_len: usize,
}

impl SearchInternalState {
    pub fn time_passed(&self) -> bool {
        self.timer.elapsed().as_millis() > u128::from(self.max_time)
    }
}

/// Searches for the best move in a specific state
pub fn search(state: &mut State, config: SearchConfig, stop_flag: &AtomicBool) -> Option<Move> {
    // To keep things simple, it sets a max depth even if search is infinite. It's high enough
    // and makes it look like it's infinite.
    let max_depth = if config.infinite || config.depth > MAX_DEPTH as u8 {
        MAX_DEPTH as u8
    } else {
        config.depth
    };

    let max_time = if config.movetime > 0 {
        // If a specific move time is provided, it uses that
        config.movetime
    } else {
        let remaining_time = if state.white_playing() {
            config.wtime
        } else {
            config.btime
        };

        let portion = remaining_time / 20;

        // Otherwise, it checks the remaining time for the player and uses the 5% of that
        if config.infinite || remaining_time == 0 {
            u64::MAX // If the search is infinite, the max time is high enough to represent that
        } else if portion > BUDGETED_MOVE_TIME {
            // If the portion if higher than a certain limit, it's capped to that limit
            BUDGETED_MOVE_TIME
        } else if portion == 0 {
            1 // 1 millisecond is the absolute minimum
        } else {
            portion
        }
    };

    let mut best_move = Move::empty();
    let mut internal_state = SearchInternalState {
        white_side: state.white_playing(),
        max_depth: 0,
        max_time,
        nodes_searched: 0,
        timer: Instant::now(),
        pv: [Move::empty(); MAX_PV_LEN],
        pv_len: [0; MAX_DEPTH],
        last_pv: [Move::empty(); MAX_DEPTH],
        last_pv_len: 0,
    };

    // Uses iterative deepening to find the best move per depth.
    // If the search operations is stopped, it returns the best move already found.
    for depth in 1..=max_depth {
        internal_state.max_depth = depth;

        // The internal search operation using negamax
        let (score, stop) = search_internal(
            state,
            &mut internal_state,
            stop_flag,
            0,
            1,
            MIN_SEARCH_BOUND,
            MAX_SEARCH_BOUND,
        );

        if stop {
            break;
        }

        // Debugging info to evaluate performance and credibility
        let elapsed = internal_state.timer.elapsed();
        let nps = if elapsed.as_millis() == 0 {
            0_u128
        } else {
            (u128::from(internal_state.nodes_searched) * 1000) / elapsed.as_millis()
        };

        // Keeps the last pv
        for i in 0..internal_state.pv_len[0] {
            internal_state.last_pv[i] = internal_state.pv[i];
        }
        internal_state.last_pv_len = internal_state.pv_len[0];

        let pv_str = internal_state
            .last_pv
            .iter()
            .take(internal_state.pv_len[0])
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
                (internal_state.pv_len[0] + 1).div_ceil(2),
                internal_state.nodes_searched,
                elapsed.as_millis(),
                nps,
                pv_str
            );
        } else if score <= -CHECKMATE_SCORE + 1000 {
            println!(
                "info depth {depth} score mate -{} nodes {} time {:?} nps {} pv {}",
                internal_state.pv_len[0].div_ceil(2),
                internal_state.nodes_searched,
                elapsed.as_millis(),
                nps,
                pv_str
            );
        } else {
            println!(
                "info depth {depth} score cp {} nodes {} time {:?} nps {} pv {}",
                score,
                internal_state.nodes_searched,
                elapsed.as_millis(),
                nps,
                pv_str
            );
        }

        // If the search operation is stopped or the time limit has been reached, it
        // returns the best move already found
        if stop || internal_state.time_passed() {
            break;
        }

        best_move = internal_state.pv[0];
    }

    if best_move == Move::empty() {
        return None;
    }

    Some(best_move)
}

fn search_internal(
    state: &mut State,
    internal_state: &mut SearchInternalState,
    stop_flag: &AtomicBool,
    depth: u8,
    maximizing_player: i16,
    a: i16,
    b: i16,
) -> (i16, bool) {
    internal_state.pv_len[depth as usize] = 0;

    // Every 4096 nodes, we check if there is a command to stop or time limit has been reached.
    // In that case, the whole search process ends and returns the best move
    // already discovered
    internal_state.nodes_searched += 1;
    if internal_state.nodes_searched % 4096 == 0
        && (stop_flag.load(Ordering::Relaxed) || internal_state.time_passed())
    {
        return (0, true);
    }

    if depth > 0 && state.is_repeated() {
        return (0, false);
    }

    // Generates the available moves
    let mut moves = [Move::empty(); 256];
    let mut move_scores = [0_i16; 256];
    let total_moves = state.calculate_moves(&mut moves, false);
    let mut value = MIN_SEARCH_BOUND;
    let mut new_a = a;
    let mut found_legal_moves = false;
    let mut best_move_lookup = true;
    let exceeded_half_clock_limit = depth > 0 && state.half_move_clock() >= 100;

    // Scores the provided moves
    score_moves(
        state,
        &moves,
        total_moves,
        &mut move_scores,
        depth as usize,
        &internal_state.last_pv,
        internal_state.last_pv_len,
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

        found_legal_moves = true;

        let (score, stop) = if depth == internal_state.max_depth - 1 {
            evaluate_captures(
                state,
                internal_state,
                stop_flag,
                depth + 1,
                -maximizing_player,
                -b,
                -new_a,
            )
        } else {
            search_internal(
                state,
                internal_state,
                stop_flag,
                depth + 1,
                -maximizing_player,
                -b,
                -new_a,
            )
        };

        state.unapply_move(move_application);

        if stop {
            return (0, true);
        }

        if -score > value {
            value = -score;
        }

        if value > new_a {
            new_a = value;

            // Calculates the principal variation for the current depth
            let pv_index = depth as usize * MAX_DEPTH;
            let pv_index_next = (depth + 1) as usize * MAX_DEPTH;

            internal_state.pv[pv_index] = moves[i];
            internal_state.pv_len[depth as usize] = internal_state.pv_len[(depth + 1) as usize] + 1;
            for j in 0..internal_state.pv_len[(depth + 1) as usize] {
                internal_state.pv[pv_index + 1 + j] = internal_state.pv[pv_index_next + j];
            }
        }

        if new_a >= b {
            break;
        }
    }

    // If no valid moves are found, it means that the current position
    // is an end game (either stalemate or checkmate)
    if !found_legal_moves {
        if state.is_king_attacked() {
            if state.white_playing() == internal_state.white_side {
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

    (value, false)
}

/// Evaluates only captures (quiescence)
fn evaluate_captures(
    state: &mut State,
    internal_state: &mut SearchInternalState,
    stop_flag: &AtomicBool,
    depth: u8,
    maximizing_player: i16,
    a: i16,
    b: i16,
) -> (i16, bool) {
    // Every 4096 nodes, we check if there is a command to stop or time limit has been reached.
    // In that case, the whole search process ends and returns the best move
    // already discovered
    internal_state.nodes_searched += 1;
    if internal_state.nodes_searched % 4096 == 0
        && (stop_flag.load(Ordering::Relaxed) || internal_state.time_passed())
    {
        return (0, true);
    }

    let mut value = maximizing_player * state.evaluate(internal_state.white_side);
    let mut new_a = if value > a { value } else { a };

    if new_a >= b {
        return (value, false);
    }

    // Generates the available moves
    let mut moves = [Move::empty(); 256];
    let mut move_scores = [0_i16; 256];
    let total_moves = state.calculate_moves(&mut moves, true);

    // Scores the provided moves
    score_moves(
        state,
        &moves,
        total_moves,
        &mut move_scores,
        depth as usize,
        &internal_state.last_pv,
        internal_state.last_pv_len,
    );

    for i in 0..total_moves {
        // Switch the current move with the one with the best score. This helps
        // prune unnecessary moves early on.
        switch_with_best_move(&mut moves, total_moves, &mut move_scores, i);

        // Pseudolegal move check
        let move_application = state.apply_move(moves[i]);
        if !state.is_legal() {
            state.unapply_move(move_application);
            continue;
        }

        let (score, stop) = evaluate_captures(
            state,
            internal_state,
            stop_flag,
            depth + 1,
            -maximizing_player,
            -b,
            -new_a,
        );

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
    state: &State,
    moves: &[Move; 256],
    total_moves: usize,
    move_scores: &mut [i16; 256],
    depth: usize,
    last_pv: &[Move; MAX_DEPTH],
    last_pv_len: usize,
) {
    for (i, player_move) in moves.iter().take(total_moves).enumerate() {
        move_scores[i] = if depth < last_pv_len && *player_move == last_pv[depth] {
            i16::MIN
        } else if player_move.is_capture() && player_move.is_promotion() {
            -30 - i16::from(player_move.promotion_piece_type().points())
        } else if player_move.move_type() == MoveType::EnPassantCapture {
            -20
        } else if player_move.is_capture() {
            -20 + (i16::from(state.square(player_move.origin_square() as usize).points())
                - i16::from(
                    state
                        .square(player_move.destination_square() as usize)
                        .points(),
                ))
        } else if player_move.is_promotion() {
            -10 - i16::from(player_move.promotion_piece_type().points())
        } else {
            i16::MAX
        };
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
