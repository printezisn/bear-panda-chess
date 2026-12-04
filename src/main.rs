#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::large_stack_arrays)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::unreadable_literal)]
#![allow(clippy::decimal_bitwise_operands)]
#[allow(clippy::needless_range_loop)]
mod chessboard;
mod engine;
mod uci;

use uci::UciRunner;

fn main() {
    let mut runner = UciRunner::new();

    runner.read();
}
