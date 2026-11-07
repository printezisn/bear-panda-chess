#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::large_stack_arrays)]

mod chessboard;
mod performance;

use performance::perft;

fn main() {
    perft(5);
}
