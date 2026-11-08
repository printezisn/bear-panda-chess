#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::large_stack_arrays)]
#![allow(clippy::too_many_arguments)]

mod chessboard;
mod performance;
mod search;
mod uci;

use uci::UciRunner;

fn main() {
    let mut runner = UciRunner::new();

    runner.run();
}
