use super::chessboard::piece_move::Move;
use super::chessboard::state::State;

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

/// Searches for the best move in a specific state
pub fn search(state: &mut State, max_depth: u8, stop_flag: &AtomicBool) -> Option<Move> {
    let mut best_move = Move::empty();
    let mut nodes_searched = 0_u16;

    for depth in 1..=max_depth {
        let mut new_best_move = Move::empty();

        let (_, stop) = search_internal(
            state,
            0,
            depth,
            state.white_playing(),
            1,
            -31_000,
            31_000,
            &mut nodes_searched,
            &mut new_best_move,
            stop_flag,
        );

        if stop {
            break;
        }

        best_move = new_best_move;
    }

    if best_move == Move::empty() {
        return None;
    }

    Some(best_move)
}

fn search_internal(
    state: &mut State,
    depth: u8,
    max_depth: u8,
    white_side: bool,
    maximizing_player: i16,
    a: i16,
    b: i16,
    nodes_searched: &mut u16,
    best_move: &mut Move,
    stop_flag: &AtomicBool,
) -> (i16, bool) {
    // Every 4096 nodes, we check if there is a command to stop.
    // In that case, the whole search process ends and returns the best move
    // already discovered
    *nodes_searched += 1;
    if *nodes_searched == 4096 {
        *nodes_searched = 0;
        if stop_flag.load(Ordering::Relaxed) {
            return (0, true);
        }
    }

    // If the maximum depth is reached, the search stops, evaluates the current position
    // and returns that score. That happens because the engine can't check all the possible
    // combinations, so it stops after a number of moves and evaluates the current state.
    if depth >= max_depth {
        return (maximizing_player * state.evaluate(white_side), false);
    }

    // if it's a stalemate, the search stops and the score is 0 (tie)
    if state.is_stalemate() {
        return (0, false);
    }

    // Generates the available moves
    let mut moves = [Move::empty(); 256];
    let total_moves = state.calculate_moves(&mut moves);
    let mut value = -31_000;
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
            depth + 1,
            max_depth,
            white_side,
            -maximizing_player,
            -b,
            -new_a,
            nodes_searched,
            best_move,
            stop_flag,
        );

        state.unapply_move(move_application);

        if stop {
            return (0, true);
        }

        if -score > value {
            value = -score;

            if depth == 0 {
                *best_move = *player_move;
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
            if state.white_playing() == white_side {
                return (maximizing_player * -(25_000 - i16::from(depth)), false);
            }

            return (maximizing_player * (25_000 - i16::from(depth)), false);
        }

        return (0, false);
    }

    (value, false)
}
