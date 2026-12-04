use std::io::{self, BufRead};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread;
use std::thread::JoinHandle;

use super::chessboard::notation::{algebraic_move_to_indexes, indexes_to_algebraic_move};
use super::chessboard::piece_move::Move;
use super::chessboard::state::State;
use super::engine::performance::perft;
use super::engine::search::Search;
use super::engine::transposition_table::TranspositionTable;

const INITIAL_FEN_NOTATION: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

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
    search: Search,
    hash_size: usize,
    total_threads: u8,
    move_overhead: u64,
    transposition_table: Arc<TranspositionTable>,
}

impl UciRunner {
    /// Creates a new UCI runner instance
    pub fn new() -> Self {
        Self {
            state: State::from_fen_notation(INITIAL_FEN_NOTATION).unwrap(),
            search: Search::new(100),
            hash_size: 16,
            total_threads: 4,
            move_overhead: 100,
            transposition_table: Arc::new(TranspositionTable::new(16)),
        }
    }

    /// Reads commands from standard input
    pub fn read(&mut self) {
        let (sx, rx) = mpsc::channel::<(String, bool)>();
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_flag_input_clone = Arc::clone(&stop_flag);
        let running_go = Arc::new(AtomicBool::new(false));
        let running_go_input_clone = Arc::clone(&running_go);

        // Thread that waits for input
        thread::spawn(move || {
            let stdin = io::stdin();

            for result in stdin.lock().lines() {
                if let Ok(line) = result {
                    let line_parts = line.split_whitespace().collect::<Vec<&str>>();

                    if line_parts.is_empty() {
                        continue;
                    }

                    if line_parts[0] == "stop" && running_go_input_clone.load(Ordering::Relaxed) {
                        stop_flag_input_clone.store(true, Ordering::Relaxed);
                        continue;
                    }
                    if line_parts[0] == "isready" && running_go_input_clone.load(Ordering::Relaxed)
                    {
                        println!("readyok");
                        continue;
                    }
                    if line_parts[0] == "quit" && running_go_input_clone.load(Ordering::Relaxed) {
                        stop_flag_input_clone.store(true, Ordering::Relaxed);
                    }
                    if line_parts[0] == "go" {
                        stop_flag_input_clone.store(false, Ordering::Relaxed);
                        running_go_input_clone.store(true, Ordering::Relaxed);
                    }

                    let is_go = line_parts[0] == "go";

                    if let Err(err) = sx.send((line, is_go)) {
                        running_go_input_clone.store(false, Ordering::Relaxed);
                        eprintln!("An error occured: {err:?}");
                    }
                } else {
                    if let Err(err) = sx.send(("quit".to_string(), false)) {
                        eprintln!("An error occured: {err:?}");
                    }

                    break;
                }
            }
        });

        for (line, is_go) in rx {
            let result = self.run(line.as_str(), &stop_flag);
            if is_go {
                running_go.store(false, Ordering::Relaxed);
            }

            if let Ok(outcome) = result
                && !outcome
            {
                break;
            } else if let Err(err) = result {
                eprintln!("{err}");
            }
        }
    }

    /// Parses a line and runs the required command
    pub fn run(&mut self, line: &str, stop_flag: &Arc<AtomicBool>) -> Result<bool, String> {
        let line_parts: Vec<&str> = line.split_whitespace().collect();

        if line_parts.is_empty() {
            return Ok(true);
        }

        if line_parts[0] == "uci" {
            println!("id name Bear Panda Chess");
            println!("id author Nikos Printezis");
            println!("option name Hash type spin default 16 min 1 max 1024");
            println!("option name Threads type spin default 4 min 1 max 16");
            println!("option name Clear Hash type button");
            println!("option name Move Overhead type spin default 100 min 0 max 10000");
            println!("uciok");
        } else if line_parts[0] == "isready" {
            println!("readyok");
        } else if line_parts[0] == "quit" {
            return Ok(false);
        } else if line_parts[0] == "ucinewgame" {
            self.state = State::from_fen_notation(INITIAL_FEN_NOTATION).unwrap();
            self.search = Search::new(self.move_overhead);
            self.transposition_table = Arc::new(TranspositionTable::new(self.hash_size));
        } else if line_parts[0] == "d" {
            self.state.print_bitboard();
            println!();
            println!("{}", self.state.get_fen_notation());
        } else if line_parts[0] == "perft" {
            let depth = parse_arg::<u8>(&line_parts, 1)?;

            perft(depth);
        } else if line_parts[0] == "setoption" {
            let mut index = 0_usize;
            let mut name = String::new();
            let mut value = String::new();

            while index < line_parts.len() {
                if line_parts[index] == "name" {
                    index += 1;
                    while index < line_parts.len() && line_parts[index] != "value" {
                        if !name.is_empty() {
                            name += " ";
                        }
                        name += line_parts[index];
                        index += 1;
                    }
                } else if line_parts[index] == "value" {
                    index += 1;
                    while index < line_parts.len() {
                        if !value.is_empty() {
                            value += " ";
                        }
                        value += line_parts[index];
                        index += 1;
                    }
                } else {
                    index += 1;
                }
            }

            if name == "Hash" {
                if let Ok(hash_size) = value.parse::<usize>() {
                    self.hash_size = hash_size;
                    self.transposition_table = Arc::new(TranspositionTable::new(self.hash_size));
                } else {
                    return Err("The value is not a valid number".to_string());
                }
            } else if name == "Threads" {
                if let Ok(total_threads) = value.parse::<u8>() {
                    self.total_threads = if (1..=16).contains(&total_threads) {
                        total_threads
                    } else {
                        4
                    };
                } else {
                    return Err("The value is not a valid number".to_string());
                }
            } else if name == "Clear Hash" {
                self.transposition_table = Arc::new(TranspositionTable::new(self.hash_size));
            } else if name == "Move Overhead" {
                if let Ok(move_overhead) = value.parse::<u64>() {
                    self.move_overhead = if move_overhead <= 10000 {
                        move_overhead
                    } else {
                        100
                    };

                    self.search.set_move_overhead(self.move_overhead);
                } else {
                    return Err("The value is not a valid number".to_string());
                }
            }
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
                    let total_moves = self.state.calculate_moves(&mut available_moves, false);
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

            self.search.reset_params();

            while index < line_parts.len() {
                match line_parts[index] {
                    "wtime" => {
                        self.search
                            .set_wtime(parse_arg(&line_parts, index + 1).unwrap_or(0));
                        index += 1;
                    }
                    "btime" => {
                        self.search
                            .set_btime(parse_arg(&line_parts, index + 1).unwrap_or(0));
                        index += 1;
                    }
                    "winc" => {
                        self.search
                            .set_winc(parse_arg(&line_parts, index + 1).unwrap_or(0));
                        index += 1;
                    }
                    "binc" => {
                        self.search
                            .set_binc(parse_arg(&line_parts, index + 1).unwrap_or(0));
                        index += 1;
                    }
                    "movestogo" => {
                        self.search
                            .set_movestogo(parse_arg(&line_parts, index + 1).unwrap_or(0));
                        index += 1;
                    }
                    "movetime" => {
                        self.search
                            .set_movetime(parse_arg(&line_parts, index + 1).unwrap_or(0));
                        index += 1;
                    }
                    "depth" => {
                        self.search
                            .set_depth(parse_arg(&line_parts, index + 1).unwrap_or(u8::MAX));
                        index += 1;
                    }
                    "infinite" => {
                        self.search.set_infinite(true);
                    }
                    _ => {}
                }

                index += 1;
            }

            self.transposition_table.bump_current_age();

            // Runs Lazy SMP
            let mut join_handles = Vec::<JoinHandle<_>>::new();
            for _ in 0..self.total_threads - 1 {
                let mut state = self.state.clone();
                let mut search = self.search.clone();
                let transposition_table = Arc::clone(&self.transposition_table);
                let stop_flag_clone = Arc::clone(stop_flag);

                join_handles.push(thread::spawn(move || {
                    search.search(&mut state, &transposition_table, false, &stop_flag_clone);
                }));
            }

            let mut state = self.state.clone();
            let result = self
                .search
                .search(&mut state, &self.transposition_table, true, stop_flag);

            // Wait for all threads to finish
            stop_flag.store(true, Ordering::Relaxed);
            for join_handle in join_handles {
                if let Err(err) = join_handle.join() {
                    return Err(format!("An error occured: {err:?}"));
                }
            }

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
        }

        Ok(true)
    }
}
