#![allow(dead_code)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::large_stack_arrays)]

mod chessboard;

use chessboard::piece_move::Move;
use chessboard::piece_move::MoveType;
use chessboard::state::State;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("\x1b[93mFEN notation not provided.\x1b[0m");
        return ExitCode::from(1);
    }

    let state_result = State::from_fen_notation(args.get(1).unwrap());

    match state_result {
        Err(error) => {
            eprintln!("\x1b[93mThe FEN notation is invalid: {error:?}\x1b[0m");
            ExitCode::from(2)
        }
        Ok(state) => {
            state.print_bitboard();
            println!();

            let mut moves = [Move::new(0, 0, MoveType::QuietMove); 256];
            let total_moves = state.calculate_moves(&mut moves);

            for player_move in moves.iter().take(total_moves) {
                println!("{player_move:?}");
            }

            ExitCode::from(0)
        }
    }
}
