use std::io;
use std::io::BufRead;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread;

use super::chessboard::notation::{algebraic_move_to_indexes, indexes_to_algebraic_move};
use super::chessboard::piece_move::Move;
use super::chessboard::state::State;
use super::performance::perft;
use super::search::search;

const INITIAL_FEN_NOTATION: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const MAX_DEPTH: u8 = 10;

/// Parses an argument of type T and validates it
fn parse_arg<T: std::str::FromStr>(line_parts: &[&str], index: usize) -> Result<T, String> {
    if index >= line_parts.len() {
        return Err(format!("Argument with index {index} doesn't exist."));
    }

    if let Ok(arg) = line_parts[index].parse::<T>() {
        return Ok(arg);
    }

    Err(format!(
        "Argument with index {index} is an invalid argument."
    ))
}

/// Combines all arguments, in a specific index range, together
fn combine_args(
    line_parts: &[&str],
    start_index: usize,
    end_index: usize,
) -> Result<String, String> {
    let mut result = String::new();

    for index in start_index..=end_index {
        if index >= line_parts.len() {
            return Err(format!("Argument with index {index} doesn't exist."));
        }

        if index > start_index {
            result += " ";
        }

        result += line_parts[index];
    }

    Ok(result)
}

/// Parser used to parse UCI commands and run them
pub struct UciRunner {
    state: State,
    wtime: u64,
    btime: u64,
    winc: u64,
    binc: u64,
    movestogo: u64,
    movetime: u64,
    infinite: bool,
    depth: u8,
}

impl UciRunner {
    /// Creates a new UCI runner instance
    pub fn new() -> Self {
        Self {
            state: State::from_fen_notation(INITIAL_FEN_NOTATION).unwrap(),
            wtime: 0,
            btime: 0,
            winc: 0,
            binc: 0,
            movestogo: 0,
            movetime: 0,
            infinite: false,
            depth: MAX_DEPTH,
        }
    }

    /// Resets the parameters to their original state
    fn reset_params(&mut self) {
        self.wtime = 0;
        self.btime = 0;
        self.winc = 0;
        self.binc = 0;
        self.movestogo = 0;
        self.movetime = 0;
        self.infinite = false;
        self.depth = MAX_DEPTH;
    }

    /// Waits for input and runs commands
    pub fn run(&mut self) {
        let (sx, rx) = mpsc::channel::<String>();
        let sx_clone = sx.clone();
        let stop_flag = Arc::new(AtomicBool::new(false));

        // Thread that waits for input
        thread::spawn(move || {
            let stdin = io::stdin();

            for result in stdin.lock().lines() {
                if let Ok(line) = result {
                    if let Err(err) = sx_clone.send(line) {
                        eprintln!("An error occured: {err:?}");
                    }
                } else {
                    break;
                }
            }

            if let Err(err) = sx_clone.send("quit".to_string()) {
                eprintln!("An error occured: {err:?}");
            }
        });

        for line in rx {
            let result = self.run_command(line.as_str(), &stop_flag);

            if result.is_err() {
                eprintln!("{}", result.err().unwrap());
            } else if !result.unwrap() {
                break;
            }
        }
    }

    /// Parses a line and runs the required command
    fn run_command(&mut self, line: &str, stop_flag: &Arc<AtomicBool>) -> Result<bool, String> {
        let line_parts: Vec<&str> = line.split_whitespace().collect();

        if line_parts.is_empty() {
            return Ok(true);
        }

        if line_parts[0] == "uci" {
            println!("id name Bear Panda Chess");
            println!("id author Nikos Printezis");
            println!("uciok");
        } else if line_parts[0] == "isready" {
            println!("readyok");
        } else if line_parts[0] == "quit" {
            return Ok(false);
        } else if line_parts[0] == "ucinewgame" {
            self.state = State::from_fen_notation(INITIAL_FEN_NOTATION).unwrap();
        } else if line_parts[0] == "d" {
            self.state.print_bitboard();
            println!();
            println!("{}", self.state.get_fen_notation());
        } else if line_parts[0] == "perft" {
            let depth = parse_arg::<u8>(&line_parts, 1)?;

            perft(depth);
        } else if line_parts[0] == "stop" {
            stop_flag.store(true, Ordering::Relaxed);
        } else if line_parts[0] == "position" {
            let mut index = 0_usize;
            let mut setting_moves = false;

            while index < line_parts.len() {
                if line_parts[index] == "startpos" {
                    setting_moves = false;
                    self.state = State::from_fen_notation(INITIAL_FEN_NOTATION).unwrap();
                } else if line_parts[index] == "fen" {
                    setting_moves = false;
                    let fen_notation = combine_args(&line_parts, index + 1, index + 6)?;
                    let state = State::from_fen_notation(fen_notation.as_str());

                    if let Err(err) = state {
                        return Err(format!("Invalid FEN notation: {err:?}"));
                    }

                    self.state = state.unwrap();
                    index += 1;
                } else if line_parts[index] == "moves" {
                    setting_moves = true;
                } else if setting_moves
                    && (line_parts[index].len() == 4 || line_parts[index].len() == 5)
                {
                    let position = algebraic_move_to_indexes(line_parts[index]);
                    if position.is_none() {
                        return Err(format!("Invalid move: {}", line_parts[index]));
                    }

                    let (from, to, promotion_piece_type) = position.unwrap();

                    let mut available_moves = [Move::empty(); 256];
                    let total_moves = self.state.calculate_moves(&mut available_moves);
                    let mut found_legal_move = false;

                    for player_move in available_moves.iter().take(total_moves) {
                        if player_move.origin_square() == from
                            && player_move.destination_square() == to
                            && (!player_move.is_promotion()
                                || player_move.promotion_piece_type() == promotion_piece_type)
                        {
                            let move_application = self.state.apply_move(*player_move);
                            if self.state.is_legal() {
                                found_legal_move = true;
                            } else {
                                self.state.unapply_move(move_application);
                            }

                            break;
                        }
                    }

                    if !found_legal_move {
                        return Err(format!("No legal move matches {}", line_parts[index]));
                    }
                }

                index += 1;
            }
        } else if line_parts[0] == "go" {
            let mut index = 1;

            self.reset_params();
            stop_flag.store(false, Ordering::Relaxed);

            while index < line_parts.len() {
                match line_parts[index] {
                    "wtime" => {
                        self.wtime = parse_arg(&line_parts, index + 1).unwrap_or(0);
                        index += 1;
                    }
                    "btime" => {
                        self.btime = parse_arg(&line_parts, index + 1).unwrap_or(0);
                        index += 1;
                    }
                    "winc" => {
                        self.winc = parse_arg(&line_parts, index + 1).unwrap_or(0);
                        index += 1;
                    }
                    "binc" => {
                        self.binc = parse_arg(&line_parts, index + 1).unwrap_or(0);
                        index += 1;
                    }
                    "movestogo" => {
                        self.movestogo = parse_arg(&line_parts, index + 1).unwrap_or(0);
                        index += 1;
                    }
                    "movetime" => {
                        self.movetime = parse_arg(&line_parts, index + 1).unwrap_or(0);
                        index += 1;
                    }
                    "depth" => {
                        self.depth = parse_arg(&line_parts, index + 1).unwrap_or(MAX_DEPTH);
                        index += 1;
                    }
                    "infinite" => {
                        self.infinite = true;
                    }
                    _ => {}
                }

                index += 1;
            }

            let max_depth = if self.infinite { 20 } else { self.depth };
            let mut state = self.state.clone();
            let stop_flag_clone = Arc::clone(stop_flag);

            thread::spawn(move || {
                let result = search(&mut state, max_depth, &stop_flag_clone);
                match result {
                    Some(best_move) => {
                        println!(
                            "bestmove {}",
                            indexes_to_algebraic_move(
                                best_move.origin_square(),
                                best_move.destination_square(),
                                best_move.is_promotion(),
                                best_move.promotion_piece_type()
                            )
                            .unwrap()
                        );
                    }
                    None => {
                        println!("bestmove 0000");
                    }
                }
            });
        }

        Ok(true)
    }
}
