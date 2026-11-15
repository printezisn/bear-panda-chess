use super::chessboard::piece_move::Move;
use super::chessboard::state::State;

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::time::Instant;

const BUDGETED_MOVE_TIME: u64 = 30;
const MIN_SEARCH_BOUND: i16 = -31_000;
const MAX_SEARCH_BOUND: i16 = 31_000;
const CHECKMATE_SCORE: i16 = 25_000;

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
    pub nodes_searched: u16,
    pub initial_time: Instant,
    pub best_move: Move,
}

/// Searches for the best move in a specific state
pub fn search(state: &mut State, config: SearchConfig, stop_flag: &AtomicBool) -> Option<Move> {
    let max_depth = if config.infinite { 255 } else { config.depth };
    let max_time = if config.movetime > 0 {
        config.movetime
    } else if state.white_playing() && config.wtime > 0 && config.wtime < BUDGETED_MOVE_TIME {
        config.wtime - 1
    } else if !state.white_playing() && config.btime > 0 && config.btime < BUDGETED_MOVE_TIME {
        config.btime - 1
    } else {
        BUDGETED_MOVE_TIME
    };

    let mut internal_state = SearchInternalState {
        white_side: state.white_playing(),
        max_depth: 0,
        max_time,
        nodes_searched: 0,
        initial_time: Instant::now(),
        best_move: Move::empty(),
    };

    for depth in 1..=max_depth {
        internal_state.max_depth = depth;
        internal_state.best_move = Move::empty();

        let (_, _) = search_internal(
            state,
            &mut internal_state,
            stop_flag,
            0,
            i16::from(state.white_playing()),
            MIN_SEARCH_BOUND,
            MAX_SEARCH_BOUND,
        );
    }

    if internal_state.best_move == Move::empty() {
        return None;
    }

    Some(internal_state.best_move)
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
    // Every 4096 nodes, we check if there is a command to stop.
    // In that case, the whole search process ends and returns the best move
    // already discovered
    internal_state.nodes_searched += 1;
    if internal_state.nodes_searched == 4096 {
        internal_state.nodes_searched = 0;
        if stop_flag.load(Ordering::Relaxed)
            || internal_state.initial_time.elapsed().as_secs() >= internal_state.max_time
        {
            return (0, true);
        }
    }

    // If the maximum depth is reached, the search stops, evaluates the current position
    // and returns that score. That happens because the engine can't check all the possible
    // combinations, so it stops after a number of moves and evaluates the current state.
    if depth >= internal_state.max_depth {
        return (
            maximizing_player * state.evaluate(internal_state.white_side),
            false,
        );
    }

    // Generates the available moves
    let mut moves = [Move::empty(); 256];
    let total_moves = state.calculate_moves(&mut moves);
    let mut value = MIN_SEARCH_BOUND;
    let mut new_a = a;
    let mut found_legal_moves = false;

    for player_move in moves.iter().take(total_moves) {
        // Pseudolegal move check
        let move_application = state.apply_move(*player_move);
        if !state.is_legal() {
            state.unapply_move(move_application);
            continue;
        }

        found_legal_moves = true;

        let (score, stop) = search_internal(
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

            if depth == 0 {
                internal_state.best_move = *player_move;
            }
        }

        if value > new_a {
            new_a = value;
        }

        if new_a >= b {
            break;
        }
    }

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
