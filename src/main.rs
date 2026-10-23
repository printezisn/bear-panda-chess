#![allow(dead_code)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::too_many_lines)]

mod chessboard;

use chessboard::state::State;

fn main() {
    let state =
        State::from_fen_notation("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    state.unwrap().demo();
}
