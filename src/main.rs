#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::large_stack_arrays)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::unreadable_literal)]

mod chessboard;
mod performance;
mod search;
mod uci;

use std::{
    io::{self, BufRead},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

use uci::UciRunner;

fn main() {
    let mut runner = UciRunner::new();

    let (sx, rx) = mpsc::channel::<String>();
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_flag_input_clone = Arc::clone(&stop_flag);

    // Thread that waits for input
    thread::spawn(move || {
        let stdin = io::stdin();

        for result in stdin.lock().lines() {
            if let Ok(line) = result {
                if line.trim() == "stop" {
                    stop_flag_input_clone.store(true, Ordering::Relaxed);
                }

                if let Err(err) = sx.send(line) {
                    eprintln!("An error occured: {err:?}");
                }
            } else {
                if let Err(err) = sx.send("quit".to_string()) {
                    eprintln!("An error occured: {err:?}");
                }

                break;
            }
        }
    });

    for line in rx {
        let result = runner.run(line.as_str(), &stop_flag);
        stop_flag.store(false, Ordering::Relaxed);

        if result.is_err() {
            eprintln!("{}", result.err().unwrap());
        } else if !result.unwrap() {
            break;
        }
    }
}
