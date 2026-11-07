#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::large_stack_arrays)]

mod chessboard;
mod performance;
mod uci;

use std::io;
use std::io::BufRead;
use uci::UciRunner;

fn main() {
    let stdin = io::stdin();
    let mut parser = UciRunner::new();

    for result in stdin.lock().lines() {
        if let Ok(line) = result {
            let result = parser.run(line.as_str());

            if result.is_err() {
                eprintln!("{}", result.err().unwrap());
            } else if !result.unwrap() {
                break;
            }
        } else {
            break;
        }
    }
}
