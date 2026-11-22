use super::super::chessboard::piece_move::Move;
use super::super::chessboard::state::State;

use std::time::Duration;

fn generate_moves_recursive(state: &mut State, depth: u8) -> u128 {
    let mut moves = [Move::empty(); 256];
    let total_moves = state.calculate_moves(&mut moves, false);
    let mut counter = 0_u128;

    for player_move in moves.iter().take(total_moves) {
        let move_application = state.apply_move(*player_move);
        if state.is_legal() {
            if depth == 1 {
                counter += 1;
            } else {
                counter += generate_moves_recursive(state, depth - 1);
            }
        }

        state.unapply_move(move_application);
    }

    counter
}

fn generate_moves(state: &mut State, depth: u8) -> (u128, Duration) {
    let now = std::time::Instant::now();

    let total_moves = generate_moves_recursive(state, depth);

    (total_moves, now.elapsed())
}

pub fn perft(max_depth: u8) {
    let fen_notations = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
    ];

    for notation in fen_notations {
        println!("Position: {notation}");

        let mut state = State::from_fen_notation(notation).unwrap();
        for depth in 1..=max_depth {
            let (total_moves, elapsed) = generate_moves(&mut state, depth);
            let nps = if elapsed.as_millis() == 0 {
                0_u128
            } else {
                (total_moves / elapsed.as_millis()) * 1000
            };

            println!("Depth {depth}: {total_moves} ({elapsed:?}). NPS: {nps}");
        }
    }
}
