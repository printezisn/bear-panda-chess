use super::zobrist::ZOBRIST_CASTLING_NUMBERS;
use super::zobrist::ZOBRIST_EN_PASSANT_NUMBERS;
use super::zobrist::ZOBRIST_PLAYER_NUMBERS;
use super::zobrist::ZOBRIST_SQUARE_NUMBERS;

use super::evaluation::pesto::END_GAME_PIECE_SCORES;
use super::evaluation::pesto::GAME_PHASE_INC;
use super::evaluation::pesto::MIDDLE_GAME_PIECE_SCORES;

use super::evaluation::pawn::evaluate_pawns;

use super::leaper_attacks::BLACK_PAWN_ATTACKS;
use super::leaper_attacks::KING_ATTACKS;
use super::leaper_attacks::KNIGHT_ATTACKS;
use super::leaper_attacks::WHITE_PAWN_ATTACKS;

use super::sliding_attacks::bishop::bishop_attacks;
use super::sliding_attacks::queen::queen_attacks;
use super::sliding_attacks::rook::rook_attacks;

use super::bitboard::Bitboard;
use super::fen::FenNotationError;
use super::fen::FenState;
use super::piece::Piece;
use super::piece::PieceType;
use super::piece_move::Move;
use super::piece_move::MoveApplication;
use super::piece_move::MoveType;

// Masks for the pawns in their first ranks (for white and black)
const RANK_1_MASK: Bitboard = Bitboard::new(255 << 8);
const RANK_6_MASK: Bitboard = Bitboard::new(255 << 48);

// Masks for the squares between a king and a rook, for castling
const WHITE_KING_CASTLE_SPACE_MASK: Bitboard = Bitboard::new(3 << 5);
const WHITE_QUEEN_CASTLE_SPACE_MASK: Bitboard = Bitboard::new(7 << 1);
const BLACK_KING_CASTLE_SPACE_MASK: Bitboard = Bitboard::new(3 << 61);
const BLACK_QUEEN_CASTLE_SPACE_MASK: Bitboard = Bitboard::new(7 << 57);

// Masks for the squares which must not be attacked in order to perform a castling
const WHITE_KING_CASTLE_ATTACK_MASK: Bitboard = Bitboard::new(7 << 4);
const WHITE_QUEEN_CASTLE_ATTACK_MASK: Bitboard = Bitboard::new(7 << 2);
const BLACK_KING_CASTLE_ATTACK_MASK: Bitboard = Bitboard::new(7 << 60);
const BLACK_QUEEN_CASTLE_ATTACK_MASK: Bitboard = Bitboard::new(7 << 58);

/// Represents a state in the chessboard
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct State {
    piece_bitboard: [Bitboard; 12],
    white_occupancy_bitboard: Bitboard,
    black_occupancy_bitboard: Bitboard,
    full_occupancy_bitboard: Bitboard,
    squares: [Piece; 64],
    white_playing: bool,
    allowed_castles: u8,
    en_passant_index: u8,
    half_move_clock: u16,
    full_move_number: u16,
    middle_game_points: i16,
    end_game_points: i16,
    game_phase: u8,
    zobrist_hash: u64,
    history: Vec<u64>,
}

impl State {
    /// Returns a new empty state
    pub fn new() -> Self {
        Self {
            piece_bitboard: [Bitboard::new(0); 12],
            white_occupancy_bitboard: Bitboard::new(0),
            black_occupancy_bitboard: Bitboard::new(0),
            full_occupancy_bitboard: Bitboard::new(0),
            squares: [Piece::Empty; 64],
            white_playing: false,
            allowed_castles: 0,
            en_passant_index: 0,
            half_move_clock: 0,
            full_move_number: 0,
            middle_game_points: 0,
            end_game_points: 0,
            game_phase: 0,
            zobrist_hash: 0,
            history: Vec::with_capacity(100),
        }
    }

    /// Creates a state object out of a FEN notation
    pub fn from_fen_notation(fen_notation: &str) -> Result<Self, FenNotationError> {
        let mut state = Self::new();
        let fen_state = FenState::from_fen_notation(fen_notation)?;

        state.squares = fen_state.squares;
        state.white_playing = fen_state.white_playing;
        state.allowed_castles = fen_state.allowed_castles;
        state.en_passant_index = fen_state.en_passant_index;
        state.half_move_clock = fen_state.half_move_clock;
        state.full_move_number = fen_state.full_move_number;

        for rank_index in (0..8).rev() {
            for file_index in 0..8 {
                let bit_index = rank_index * 8 + file_index;
                if matches!(state.squares[bit_index], Piece::Empty) {
                    continue;
                }

                let piece_index = state.squares[bit_index] as usize;
                let is_white = piece_index < 6;

                state.piece_bitboard[piece_index] =
                    state.piece_bitboard[piece_index].set(bit_index as u8);

                state.full_occupancy_bitboard = state.full_occupancy_bitboard.set(bit_index as u8);
                if is_white {
                    state.white_occupancy_bitboard =
                        state.white_occupancy_bitboard.set(bit_index as u8);
                } else {
                    state.black_occupancy_bitboard =
                        state.black_occupancy_bitboard.set(bit_index as u8);
                }

                state.add_piece_points(state.squares[bit_index], bit_index);
                state.zobrist_hash ^= ZOBRIST_SQUARE_NUMBERS[piece_index * 64 + bit_index];
            }
        }

        state.zobrist_hash ^= ZOBRIST_CASTLING_NUMBERS[state.allowed_castles as usize]
            ^ ZOBRIST_EN_PASSANT_NUMBERS[state.en_passant_index as usize]
            ^ ZOBRIST_PLAYER_NUMBERS[usize::from(state.white_playing)];

        state.history.push(state.zobrist_hash);

        Ok(state)
    }

    /// Adds points for a piece in a certain square
    fn add_piece_points(&mut self, piece: Piece, square: usize) {
        if piece == Piece::Empty {
            return;
        }

        let index = piece as usize;

        self.game_phase += GAME_PHASE_INC[index];
        if index < 6 {
            self.middle_game_points += MIDDLE_GAME_PIECE_SCORES[index][square];
            self.end_game_points += END_GAME_PIECE_SCORES[index][square];
        } else {
            self.middle_game_points -= MIDDLE_GAME_PIECE_SCORES[index][square];
            self.end_game_points -= END_GAME_PIECE_SCORES[index][square];
        }
    }

    /// Removes points for a piece in a certain square
    fn remove_piece_points(&mut self, piece: Piece, square: usize) {
        if piece == Piece::Empty {
            return;
        }

        let index = piece as usize;

        self.game_phase -= GAME_PHASE_INC[index];
        if index < 6 {
            self.middle_game_points -= MIDDLE_GAME_PIECE_SCORES[index][square];
            self.end_game_points -= END_GAME_PIECE_SCORES[index][square];
        } else {
            self.middle_game_points += MIDDLE_GAME_PIECE_SCORES[index][square];
            self.end_game_points += END_GAME_PIECE_SCORES[index][square];
        }
    }

    /// Returns the piece at a certain square
    pub fn square(&self, i: usize) -> Piece {
        self.squares[i]
    }

    /// Returns the current value of the half move clock
    pub fn half_move_clock(&self) -> u16 {
        self.half_move_clock
    }

    /// Returns the current value of the full move number
    pub fn full_move_number(&self) -> u16 {
        self.full_move_number
    }

    /// Returns the zobrist hash of the state
    pub fn zobrist_hash(&self) -> u64 {
        self.zobrist_hash
    }

    /// Evaluates the current state and returns the points, based on a specific player's side
    pub fn evaluate(&self, white_side: bool) -> i16 {
        let middle_game_score = i32::from(if white_side {
            self.middle_game_points
        } else {
            -self.middle_game_points
        });

        let end_game_score = i32::from(if white_side {
            self.end_game_points
        } else {
            -self.end_game_points
        });

        let middle_game_phase = i32::from(if self.game_phase > 24 {
            24
        } else {
            self.game_phase
        });

        let end_game_phase = 24 - middle_game_phase;

        let mut score =
            ((middle_game_score * middle_game_phase + end_game_score * end_game_phase) / 24) as i16;

        if white_side {
            score += evaluate_pawns(
                self.piece_bitboard[Piece::WhitePawn as usize],
                self.piece_bitboard[Piece::BlackPawn as usize],
                true,
            ) - evaluate_pawns(
                self.piece_bitboard[Piece::BlackPawn as usize],
                self.piece_bitboard[Piece::WhitePawn as usize],
                false,
            );
        } else {
            score += evaluate_pawns(
                self.piece_bitboard[Piece::BlackPawn as usize],
                self.piece_bitboard[Piece::WhitePawn as usize],
                false,
            ) - evaluate_pawns(
                self.piece_bitboard[Piece::WhitePawn as usize],
                self.piece_bitboard[Piece::BlackPawn as usize],
                true,
            );
        }

        score
    }

    /// Indicates if the current player is the white
    pub fn white_playing(&self) -> bool {
        self.white_playing
    }

    /// Checks if the current player has only a king and pawns
    pub fn has_only_king_and_pawns(&self) -> bool {
        if self.white_playing {
            self.white_occupancy_bitboard
                .and(
                    self.piece_bitboard[Piece::WhiteKing as usize]
                        .or(self.piece_bitboard[Piece::WhitePawn as usize])
                        .not(),
                )
                .value()
                == 0
        } else {
            self.black_occupancy_bitboard
                .and(
                    self.piece_bitboard[Piece::BlackKing as usize]
                        .or(self.piece_bitboard[Piece::BlackPawn as usize])
                        .not(),
                )
                .value()
                == 0
        }
    }

    /// Converts the state to fen notation
    #[allow(dead_code)]
    pub fn get_fen_notation(&self) -> String {
        FenState {
            squares: self.squares,
            white_playing: self.white_playing,
            allowed_castles: self.allowed_castles,
            en_passant_index: self.en_passant_index,
            half_move_clock: self.half_move_clock,
            full_move_number: self.full_move_number,
        }
        .to_fen_notation()
    }

    /// Prints the chessboard to the terminal
    #[allow(dead_code)]
    pub fn print_bitboard(&self) {
        for rank_index in (0..8).rev() {
            for file_index in 0..8 {
                let index = rank_index * 8 + file_index;

                let piece = match self.squares[index] {
                    Piece::BlackBishop => 'b',
                    Piece::BlackKing => 'k',
                    Piece::BlackKnight => 'n',
                    Piece::BlackPawn => 'p',
                    Piece::BlackQueen => 'q',
                    Piece::BlackRook => 'r',
                    Piece::WhiteBishop => 'B',
                    Piece::WhiteKing => 'K',
                    Piece::WhiteKnight => 'N',
                    Piece::WhitePawn => 'P',
                    Piece::WhiteQueen => 'Q',
                    Piece::WhiteRook => 'R',
                    Piece::Empty => 'E',
                };

                print!("{piece}  ");
            }

            println!();
        }
    }

    /// Calculates if any of the passed squares are being attacked
    fn are_squares_attacked(&self, white_playing: bool, squares: Bitboard) -> bool {
        let mut squares = squares;

        let knights_index = Piece::from_piece_type(PieceType::Knight, white_playing) as usize;
        let kings_index = Piece::from_piece_type(PieceType::King, white_playing) as usize;
        let bishops_index = Piece::from_piece_type(PieceType::Bishop, white_playing) as usize;
        let queens_index = Piece::from_piece_type(PieceType::Queen, white_playing) as usize;
        let rooks_index = Piece::from_piece_type(PieceType::Rook, white_playing) as usize;
        let pawns_index = Piece::from_piece_type(PieceType::Pawn, white_playing) as usize;

        let bishops_mask = self.piece_bitboard[bishops_index].or(self.piece_bitboard[queens_index]);
        let rooks_mask = self.piece_bitboard[rooks_index].or(self.piece_bitboard[queens_index]);

        let pawn_attacks = if white_playing {
            &BLACK_PAWN_ATTACKS
        } else {
            &WHITE_PAWN_ATTACKS
        };

        while let Some(index) = squares.least_significant_set_bit() {
            // Check if any pawn is attacking
            if pawn_attacks[index as usize]
                .and(self.piece_bitboard[pawns_index])
                .value()
                != 0
            {
                return true;
            }

            // Check if any knight is attacking
            if KNIGHT_ATTACKS[index as usize]
                .and(self.piece_bitboard[knights_index])
                .value()
                != 0
            {
                return true;
            }

            // Check if any king is attacking
            if KING_ATTACKS[index as usize]
                .and(self.piece_bitboard[kings_index])
                .value()
                != 0
            {
                return true;
            }

            // Check if any bishop or queen is attacking
            if bishop_attacks(index as usize, self.full_occupancy_bitboard)
                .and(bishops_mask)
                .value()
                != 0
            {
                return true;
            }

            // Check if any rook or queen is attacking
            if rook_attacks(index as usize, self.full_occupancy_bitboard)
                .and(rooks_mask)
                .value()
                != 0
            {
                return true;
            }

            squares = squares.unset_least_significant_set_bit();
        }

        false
    }

    /// Checks if the bitboards are valid
    #[allow(dead_code)]
    fn are_bitboards_valid(&self) -> bool {
        for (square, piece) in self.squares.iter().enumerate() {
            if *piece == Piece::Empty {
                if self.white_occupancy_bitboard.is_set(square as u8)
                    || self.black_occupancy_bitboard.is_set(square as u8)
                    || self.full_occupancy_bitboard.is_set(square as u8)
                {
                    return false;
                }
            } else if (*piece as u8) < 6 {
                if !self.white_occupancy_bitboard.is_set(square as u8)
                    || self.black_occupancy_bitboard.is_set(square as u8)
                    || !self.full_occupancy_bitboard.is_set(square as u8)
                    || !self.piece_bitboard[*piece as usize].is_set(square as u8)
                {
                    return false;
                }
            } else if self.white_occupancy_bitboard.is_set(square as u8)
                || !self.black_occupancy_bitboard.is_set(square as u8)
                || !self.full_occupancy_bitboard.is_set(square as u8)
                || !self.piece_bitboard[*piece as usize].is_set(square as u8)
            {
                return false;
            }
        }

        true
    }

    /// Sets a piece in a specific square
    fn set_piece(&mut self, square: u8, piece: Piece, update_zobrist_hash: bool) {
        self.piece_bitboard[piece as usize] = self.piece_bitboard[piece as usize].set(square);
        self.full_occupancy_bitboard = self.full_occupancy_bitboard.set(square);
        if (piece as u8) < 6 {
            self.white_occupancy_bitboard = self.white_occupancy_bitboard.set(square);
        } else {
            self.black_occupancy_bitboard = self.black_occupancy_bitboard.set(square);
        }

        self.squares[square as usize] = piece;
        if update_zobrist_hash {
            let flat_index = (piece as usize) * 64 + square as usize;
            self.zobrist_hash ^= ZOBRIST_SQUARE_NUMBERS[flat_index];
        }
    }

    /// Unsets a piece in a specific square
    fn unset_piece(&mut self, square: u8, piece: Piece, update_zobrist_hash: bool) {
        self.piece_bitboard[piece as usize] = self.piece_bitboard[piece as usize].unset(square);
        self.full_occupancy_bitboard = self.full_occupancy_bitboard.unset(square);
        if (piece as u8) < 6 {
            self.white_occupancy_bitboard = self.white_occupancy_bitboard.unset(square);
        } else {
            self.black_occupancy_bitboard = self.black_occupancy_bitboard.unset(square);
        }

        self.squares[square as usize] = Piece::Empty;
        if update_zobrist_hash {
            let flat_index = (piece as usize) * 64 + square as usize;
            self.zobrist_hash ^= ZOBRIST_SQUARE_NUMBERS[flat_index];
        }
    }

    /// Moves a piece from a specific square to another
    fn move_piece(
        &mut self,
        origin_square: u8,
        dest_square: u8,
        origin_piece: Piece,
        dest_piece: Piece,
        update_zobrist_hash: bool,
    ) {
        self.unset_piece(origin_square, origin_piece, update_zobrist_hash);
        self.set_piece(dest_square, dest_piece, update_zobrist_hash);
    }

    /// Applies a move to the current state
    pub fn apply_move(&mut self, player_move: Move) -> MoveApplication {
        let origin_square = player_move.origin_square();
        let dest_square = player_move.destination_square();
        let move_type = player_move.move_type();

        // Calculates origin and destination piece (for promotions)
        let origin_piece = self.squares[origin_square as usize];
        let dest_piece = if player_move.is_promotion() {
            Piece::from_piece_type(player_move.promotion_piece_type(), self.white_playing)
        } else {
            origin_piece
        };
        let previous_piece_square = if move_type == MoveType::EnPassantCapture {
            if self.white_playing {
                self.en_passant_index - 8
            } else {
                self.en_passant_index + 8
            }
        } else {
            dest_square
        };
        let previous_piece = self.squares[previous_piece_square as usize];
        let previous_zobrist_hash = self.zobrist_hash;

        // Removes the previous piece
        if previous_piece != Piece::Empty {
            self.unset_piece(previous_piece_square, previous_piece, true);
        }

        // Moves the new piece
        self.move_piece(origin_square, dest_square, origin_piece, dest_piece, true);

        // Updates the piece points
        self.add_piece_points(dest_piece, dest_square as usize);
        self.remove_piece_points(origin_piece, origin_square as usize);
        self.remove_piece_points(previous_piece, previous_piece_square as usize);

        match move_type {
            // Moves the rook too in castling
            MoveType::KingSideCastle => {
                if self.white_playing {
                    self.remove_piece_points(Piece::WhiteRook, 7);
                    self.add_piece_points(Piece::WhiteRook, 5);

                    self.move_piece(7, 5, Piece::WhiteRook, Piece::WhiteRook, true);
                } else {
                    self.remove_piece_points(Piece::BlackRook, 63);
                    self.add_piece_points(Piece::BlackRook, 61);

                    self.move_piece(63, 61, Piece::BlackRook, Piece::BlackRook, true);
                }
            }
            MoveType::QueenSideCastle => {
                if self.white_playing {
                    self.remove_piece_points(Piece::WhiteRook, 0);
                    self.add_piece_points(Piece::WhiteRook, 3);

                    self.move_piece(0, 3, Piece::WhiteRook, Piece::WhiteRook, true);
                } else {
                    self.remove_piece_points(Piece::BlackRook, 56);
                    self.add_piece_points(Piece::BlackRook, 59);

                    self.move_piece(56, 59, Piece::BlackRook, Piece::BlackRook, true);
                }
            }
            _ => {}
        }

        // Advances the half move clock if no captures or pawn moves occur
        let previous_half_move_clock = self.half_move_clock;
        if player_move.is_capture() || origin_piece.piece_type() == PieceType::Pawn {
            self.half_move_clock = 0;
        } else {
            self.half_move_clock += 1;
        }

        // Full move number goes up when black finishes playing
        if !self.white_playing {
            self.full_move_number += 1;
        }

        // Remove white king side castling rights
        let previous_allowed_castles = self.allowed_castles;
        if origin_square == 7 || dest_square == 7 || origin_piece == Piece::WhiteKing {
            self.allowed_castles &= !1;
        }
        // Remove white queen side castling rights
        if origin_square == 0 || dest_square == 0 || origin_piece == Piece::WhiteKing {
            self.allowed_castles &= !2;
        }
        // Remove black king side castling rights
        if origin_square == 63 || dest_square == 63 || origin_piece == Piece::BlackKing {
            self.allowed_castles &= !4;
        }
        // Remove black queen side castling rights
        if origin_square == 56 || dest_square == 56 || origin_piece == Piece::BlackKing {
            self.allowed_castles &= !8;
        }

        // Sets en passant square if applicable
        let previous_en_passant_index = self.en_passant_index;
        if move_type == MoveType::DoublePawnPush {
            let opposite_piece = if self.white_playing {
                Piece::BlackPawn
            } else {
                Piece::WhitePawn
            };
            let is_en_passant = Bitboard::new(1 << dest_square)
                .shift_left()
                .or(Bitboard::new(1 << dest_square).shift_right())
                .and(self.piece_bitboard[opposite_piece as usize])
                .value()
                != 0;
            if is_en_passant {
                self.en_passant_index = if self.white_playing {
                    dest_square - 8
                } else {
                    dest_square + 8
                };
            } else {
                self.en_passant_index = 0;
            }
        } else {
            self.en_passant_index = 0;
        }

        // The next player is playing in the new turn
        self.white_playing = !self.white_playing;

        // Update the zobrist hash after the state changes
        if self.allowed_castles != previous_allowed_castles {
            self.zobrist_hash ^= ZOBRIST_CASTLING_NUMBERS[previous_allowed_castles as usize]
                ^ ZOBRIST_CASTLING_NUMBERS[self.allowed_castles as usize];
        }
        if self.en_passant_index != previous_en_passant_index {
            self.zobrist_hash ^= ZOBRIST_EN_PASSANT_NUMBERS[previous_en_passant_index as usize]
                ^ ZOBRIST_EN_PASSANT_NUMBERS[self.en_passant_index as usize];
        }
        self.zobrist_hash ^= ZOBRIST_PLAYER_NUMBERS[0] ^ ZOBRIST_PLAYER_NUMBERS[1];

        self.history.push(self.zobrist_hash);

        MoveApplication {
            origin_square,
            origin_piece,
            dest_square,
            dest_piece,
            move_type,
            previous_piece_square,
            previous_piece,
            previous_allowed_castles,
            previous_en_passant_index,
            previous_half_move_clock,
            previous_zobrist_hash,
        }
    }

    /// Applies a null move to the current state
    pub fn apply_null_move(&mut self) -> MoveApplication {
        let previous_zobrist_hash = self.zobrist_hash;
        let previous_en_passant_index = self.en_passant_index;
        let previous_half_move_clock = self.half_move_clock;

        // The next player is playing in the new turn and the current player makes no move
        self.half_move_clock += 1;
        if !self.white_playing {
            self.full_move_number += 1;
        }

        self.en_passant_index = 0;
        if self.en_passant_index != previous_en_passant_index {
            self.zobrist_hash ^= ZOBRIST_EN_PASSANT_NUMBERS[previous_en_passant_index as usize]
                ^ ZOBRIST_EN_PASSANT_NUMBERS[self.en_passant_index as usize];
        }

        self.white_playing = !self.white_playing;
        self.zobrist_hash ^= ZOBRIST_PLAYER_NUMBERS[0] ^ ZOBRIST_PLAYER_NUMBERS[1];

        self.history.push(self.zobrist_hash);

        MoveApplication {
            origin_square: 0,
            origin_piece: Piece::Empty,
            dest_square: 0,
            dest_piece: Piece::Empty,
            move_type: MoveType::QuietMove,
            previous_piece_square: 0,
            previous_piece: Piece::Empty,
            previous_allowed_castles: self.allowed_castles,
            previous_en_passant_index,
            previous_half_move_clock,
            previous_zobrist_hash,
        }
    }

    /// Indicates if the current state is legal. It's illegal if the king of the opposite color is attacked
    /// at the beginning of the turn.
    pub fn is_legal(&self) -> bool {
        let piece = Piece::from_piece_type(PieceType::King, !self.white_playing);
        !self.are_squares_attacked(self.white_playing, self.piece_bitboard[piece as usize])
    }

    /// Indicates if the current player's king is attacked or not
    pub fn is_king_attacked(&self) -> bool {
        let piece = Piece::from_piece_type(PieceType::King, self.white_playing);
        self.are_squares_attacked(!self.white_playing, self.piece_bitboard[piece as usize])
    }

    /// Checks if the current state is repeated
    pub fn is_repeated(&self) -> bool {
        for i in (4..=self.half_move_clock as usize).step_by(2) {
            if i >= self.history.len() {
                break;
            }

            if self.history[self.history.len() - 1 - i] == self.zobrist_hash {
                return true;
            }
        }

        false
    }

    /// Unapply the last applied move
    pub fn unapply_move(&mut self, move_application: MoveApplication) {
        // Return the moved pieces to their previous positions
        self.move_piece(
            move_application.dest_square,
            move_application.origin_square,
            move_application.dest_piece,
            move_application.origin_piece,
            false,
        );
        if move_application.previous_piece != Piece::Empty {
            self.set_piece(
                move_application.previous_piece_square,
                move_application.previous_piece,
                false,
            );
        }

        // Updates the piece points
        self.add_piece_points(
            move_application.origin_piece,
            move_application.origin_square as usize,
        );
        self.remove_piece_points(
            move_application.dest_piece,
            move_application.dest_square as usize,
        );
        self.add_piece_points(
            move_application.previous_piece,
            move_application.previous_piece_square as usize,
        );

        // In case of castling, return the rook to its original position
        match move_application.move_type {
            MoveType::KingSideCastle => {
                if self.white_playing {
                    self.remove_piece_points(Piece::BlackRook, 61);
                    self.add_piece_points(Piece::BlackRook, 63);

                    self.move_piece(61, 63, Piece::BlackRook, Piece::BlackRook, false);
                } else {
                    self.remove_piece_points(Piece::WhiteRook, 5);
                    self.add_piece_points(Piece::WhiteRook, 7);

                    self.move_piece(5, 7, Piece::WhiteRook, Piece::WhiteRook, false);
                }
            }
            MoveType::QueenSideCastle => {
                if self.white_playing {
                    self.remove_piece_points(Piece::BlackRook, 59);
                    self.add_piece_points(Piece::BlackRook, 56);

                    self.move_piece(59, 56, Piece::BlackRook, Piece::BlackRook, false);
                } else {
                    self.remove_piece_points(Piece::WhiteRook, 3);
                    self.add_piece_points(Piece::WhiteRook, 0);

                    self.move_piece(3, 0, Piece::WhiteRook, Piece::WhiteRook, false);
                }
            }
            _ => {}
        }

        // Set the previous metadata
        self.allowed_castles = move_application.previous_allowed_castles;
        self.en_passant_index = move_application.previous_en_passant_index;
        self.half_move_clock = move_application.previous_half_move_clock;
        if self.white_playing {
            self.full_move_number -= 1;
        }

        self.white_playing = !self.white_playing;
        self.zobrist_hash = move_application.previous_zobrist_hash;

        self.history.pop();
    }

    /// Unapply the last applied null move
    pub fn unapply_null_move(&mut self, move_application: MoveApplication) {
        // Set the previous metadata
        self.allowed_castles = move_application.previous_allowed_castles;
        self.en_passant_index = move_application.previous_en_passant_index;
        self.half_move_clock = move_application.previous_half_move_clock;
        if self.white_playing {
            self.full_move_number -= 1;
        }

        self.white_playing = !self.white_playing;
        self.zobrist_hash = move_application.previous_zobrist_hash;

        self.history.pop();
    }

    // Calculates the valid moves for the current state in the chessboard
    pub fn calculate_moves(&self, moves: &mut [Move; 256], only_captures: bool) -> usize {
        let mut total_moves: usize = 0;

        // Calculates leaper attacks for knights
        self.calculate_leaper_attacks(moves, &mut total_moves, PieceType::Knight, only_captures);

        // Calculates leaper attacks for kings
        self.calculate_leaper_attacks(moves, &mut total_moves, PieceType::King, only_captures);

        // Calculates leaper attacks for pawns
        self.calculate_leaper_attacks_for_pawns(moves, &mut total_moves);

        // Calculates sliding attacks for rooks
        self.calculate_sliding_attacks(moves, &mut total_moves, PieceType::Rook, only_captures);

        // Calculates sliding attacks for bishops
        self.calculate_sliding_attacks(moves, &mut total_moves, PieceType::Bishop, only_captures);

        // Calculates sliding attacks for queens
        self.calculate_sliding_attacks(moves, &mut total_moves, PieceType::Queen, only_captures);

        // Calculates the en passant moves
        self.calculate_en_passant_moves(moves, &mut total_moves);

        if !only_captures {
            // Calculates the available single push moves for pawns
            self.calculate_pawn_single_moves(moves, &mut total_moves);

            // Calculates the available double push moves for pawns
            self.calculate_pawn_double_moves(moves, &mut total_moves);

            // Calculates the available castling moves
            self.calculate_castling_moves(moves, &mut total_moves);
        }

        total_moves
    }

    /// Calculates the available castling moves
    fn calculate_castling_moves(&self, moves: &mut [Move; 256], total_moves: &mut usize) {
        if self.white_playing {
            if self.allowed_castles & 1 != 0
                && self
                    .full_occupancy_bitboard
                    .and(WHITE_KING_CASTLE_SPACE_MASK)
                    .value()
                    == 0
                && !self.are_squares_attacked(!self.white_playing, WHITE_KING_CASTLE_ATTACK_MASK)
            {
                moves[*total_moves] = Move::new(4, 6, MoveType::KingSideCastle);
                *total_moves += 1;
            }
            if self.allowed_castles & 2 != 0
                && self
                    .full_occupancy_bitboard
                    .and(WHITE_QUEEN_CASTLE_SPACE_MASK)
                    .value()
                    == 0
                && !self.are_squares_attacked(!self.white_playing, WHITE_QUEEN_CASTLE_ATTACK_MASK)
            {
                moves[*total_moves] = Move::new(4, 2, MoveType::QueenSideCastle);
                *total_moves += 1;
            }
        } else {
            if self.allowed_castles & 4 != 0
                && self
                    .full_occupancy_bitboard
                    .and(BLACK_KING_CASTLE_SPACE_MASK)
                    .value()
                    == 0
                && !self.are_squares_attacked(!self.white_playing, BLACK_KING_CASTLE_ATTACK_MASK)
            {
                moves[*total_moves] = Move::new(60, 62, MoveType::KingSideCastle);
                *total_moves += 1;
            }
            if self.allowed_castles & 8 != 0
                && self
                    .full_occupancy_bitboard
                    .and(BLACK_QUEEN_CASTLE_SPACE_MASK)
                    .value()
                    == 0
                && !self.are_squares_attacked(!self.white_playing, BLACK_QUEEN_CASTLE_ATTACK_MASK)
            {
                moves[*total_moves] = Move::new(60, 58, MoveType::QueenSideCastle);
                *total_moves += 1;
            }
        }
    }

    /// Calculates the en passant moves
    fn calculate_en_passant_moves(&self, moves: &mut [Move; 256], total_moves: &mut usize) {
        if self.en_passant_index == 0 {
            return;
        }

        let file = self.en_passant_index & 7;

        if self.white_playing {
            let piece_bitboard = self.piece_bitboard[Piece::WhitePawn as usize];

            if file > 0 && piece_bitboard.is_set(self.en_passant_index - 9) {
                moves[*total_moves] = Move::new(
                    u16::from(self.en_passant_index - 9),
                    u16::from(self.en_passant_index),
                    MoveType::EnPassantCapture,
                );

                *total_moves += 1;
            }

            if file < 7 && piece_bitboard.is_set(self.en_passant_index - 7) {
                moves[*total_moves] = Move::new(
                    u16::from(self.en_passant_index - 7),
                    u16::from(self.en_passant_index),
                    MoveType::EnPassantCapture,
                );

                *total_moves += 1;
            }
        } else {
            let piece_bitboard = self.piece_bitboard[Piece::BlackPawn as usize];

            if file < 7 && piece_bitboard.is_set(self.en_passant_index + 9) {
                moves[*total_moves] = Move::new(
                    u16::from(self.en_passant_index + 9),
                    u16::from(self.en_passant_index),
                    MoveType::EnPassantCapture,
                );

                *total_moves += 1;
            }

            if file > 0 && piece_bitboard.is_set(self.en_passant_index + 7) {
                moves[*total_moves] = Move::new(
                    u16::from(self.en_passant_index + 7),
                    u16::from(self.en_passant_index),
                    MoveType::EnPassantCapture,
                );

                *total_moves += 1;
            }
        }
    }

    /// Calculates the available single push moves for pawns
    fn calculate_pawn_single_moves(&self, moves: &mut [Move; 256], total_moves: &mut usize) {
        let mut moves_bitboard = if self.white_playing {
            self.piece_bitboard[Piece::WhitePawn as usize]
                .shift_up()
                .and(self.full_occupancy_bitboard.not())
        } else {
            self.piece_bitboard[Piece::BlackPawn as usize]
                .shift_down()
                .and(self.full_occupancy_bitboard.not())
        };

        while let Some(destination_index) = moves_bitboard.least_significant_set_bit() {
            if destination_index >= 56 || destination_index <= 7 {
                moves[*total_moves] = Move::new(
                    if self.white_playing {
                        destination_index as u16 - 8
                    } else {
                        destination_index as u16 + 8
                    },
                    destination_index as u16,
                    MoveType::PromotionToKnight,
                );

                moves[*total_moves + 1] = Move::new(
                    if self.white_playing {
                        destination_index as u16 - 8
                    } else {
                        destination_index as u16 + 8
                    },
                    destination_index as u16,
                    MoveType::PromotionToBishop,
                );

                moves[*total_moves + 2] = Move::new(
                    if self.white_playing {
                        destination_index as u16 - 8
                    } else {
                        destination_index as u16 + 8
                    },
                    destination_index as u16,
                    MoveType::PromotionToRook,
                );

                moves[*total_moves + 3] = Move::new(
                    if self.white_playing {
                        destination_index as u16 - 8
                    } else {
                        destination_index as u16 + 8
                    },
                    destination_index as u16,
                    MoveType::PromotionToQueen,
                );

                *total_moves += 4;
            } else {
                moves[*total_moves] = Move::new(
                    if self.white_playing {
                        destination_index as u16 - 8
                    } else {
                        destination_index as u16 + 8
                    },
                    destination_index as u16,
                    MoveType::QuietMove,
                );

                *total_moves += 1;
            }

            moves_bitboard = moves_bitboard.unset_least_significant_set_bit();
        }
    }

    /// Calculates the available double push moves for pawns
    fn calculate_pawn_double_moves(&self, moves: &mut [Move; 256], total_moves: &mut usize) {
        let mut moves_bitboard = if self.white_playing {
            self.piece_bitboard[Piece::WhitePawn as usize]
                .and(RANK_1_MASK)
                .shift_up()
                .and(self.full_occupancy_bitboard.not())
                .shift_up()
                .and(self.full_occupancy_bitboard.not())
        } else {
            self.piece_bitboard[Piece::BlackPawn as usize]
                .and(RANK_6_MASK)
                .shift_down()
                .and(self.full_occupancy_bitboard.not())
                .shift_down()
                .and(self.full_occupancy_bitboard.not())
        };

        while let Some(destination_index) = moves_bitboard.least_significant_set_bit() {
            moves[*total_moves] = Move::new(
                if self.white_playing {
                    destination_index as u16 - 16
                } else {
                    destination_index as u16 + 16
                },
                destination_index as u16,
                MoveType::DoublePawnPush,
            );

            *total_moves += 1;

            moves_bitboard = moves_bitboard.unset_least_significant_set_bit();
        }
    }

    /// Calculates the moveset for leaper attacks (knights & kings)
    fn calculate_leaper_attacks(
        &self,
        moves: &mut [Move; 256],
        total_moves: &mut usize,
        piece_type: PieceType,
        only_captures: bool,
    ) {
        let piece = Piece::from_piece_type(piece_type, self.white_playing);
        let mut piece_bitboard = self.piece_bitboard[piece as usize];
        let (occupancy_bitboard, opposite_occupancy_bitboard) = if self.white_playing {
            (self.white_occupancy_bitboard, self.black_occupancy_bitboard)
        } else {
            (self.black_occupancy_bitboard, self.white_occupancy_bitboard)
        };

        let attack_bitboards = match piece_type {
            PieceType::Knight => &KNIGHT_ATTACKS,
            _ => &KING_ATTACKS,
        };
        let mask = if only_captures {
            opposite_occupancy_bitboard
        } else {
            occupancy_bitboard.not()
        };

        while let Some(origin_index) = piece_bitboard.least_significant_set_bit() {
            let mut attacks = attack_bitboards[origin_index as usize].and(mask);

            while let Some(destination_index) = attacks.least_significant_set_bit() {
                moves[*total_moves] = Move::new(
                    origin_index as u16,
                    destination_index as u16,
                    if opposite_occupancy_bitboard.is_set(destination_index as u8) {
                        MoveType::Capture
                    } else {
                        MoveType::QuietMove
                    },
                );

                *total_moves += 1;

                attacks = attacks.unset_least_significant_set_bit();
            }

            piece_bitboard = piece_bitboard.unset_least_significant_set_bit();
        }
    }

    /// Calculates the moveset for leaper attacks for pawns
    fn calculate_leaper_attacks_for_pawns(&self, moves: &mut [Move; 256], total_moves: &mut usize) {
        let piece = Piece::from_piece_type(PieceType::Pawn, self.white_playing);
        let mut piece_bitboard = self.piece_bitboard[piece as usize];
        let opposite_occupancy_bitboard = if self.white_playing {
            self.black_occupancy_bitboard
        } else {
            self.white_occupancy_bitboard
        };

        let attack_bitboards = if self.white_playing {
            &WHITE_PAWN_ATTACKS
        } else {
            &BLACK_PAWN_ATTACKS
        };

        while let Some(origin_index) = piece_bitboard.least_significant_set_bit() {
            let mut attacks =
                attack_bitboards[origin_index as usize].and(opposite_occupancy_bitboard);

            while let Some(destination_index) = attacks.least_significant_set_bit() {
                if destination_index >= 56 || destination_index <= 7 {
                    moves[*total_moves] = Move::new(
                        origin_index as u16,
                        destination_index as u16,
                        MoveType::CaptureAndPromotionToKnight,
                    );

                    moves[*total_moves + 1] = Move::new(
                        origin_index as u16,
                        destination_index as u16,
                        MoveType::CaptureAndPromotionToBishop,
                    );

                    moves[*total_moves + 2] = Move::new(
                        origin_index as u16,
                        destination_index as u16,
                        MoveType::CaptureAndPromotionToRook,
                    );

                    moves[*total_moves + 3] = Move::new(
                        origin_index as u16,
                        destination_index as u16,
                        MoveType::CaptureAndPromotionToQueen,
                    );

                    *total_moves += 4;
                } else {
                    moves[*total_moves] = Move::new(
                        origin_index as u16,
                        destination_index as u16,
                        MoveType::Capture,
                    );

                    *total_moves += 1;
                }

                attacks = attacks.unset_least_significant_set_bit();
            }

            piece_bitboard = piece_bitboard.unset_least_significant_set_bit();
        }
    }

    /// Calculates the moveset for sliding attacks
    fn calculate_sliding_attacks(
        &self,
        moves: &mut [Move; 256],
        total_moves: &mut usize,
        piece_type: PieceType,
        only_captures: bool,
    ) {
        let piece = Piece::from_piece_type(piece_type, self.white_playing);
        let mut piece_bitboard = self.piece_bitboard[piece as usize];

        let (occupancy_bitboard, opposite_occupancy_bitboard) = if self.white_playing {
            (self.white_occupancy_bitboard, self.black_occupancy_bitboard)
        } else {
            (self.black_occupancy_bitboard, self.white_occupancy_bitboard)
        };

        let mask = if only_captures {
            opposite_occupancy_bitboard
        } else {
            occupancy_bitboard.not()
        };

        while let Some(origin_index) = piece_bitboard.least_significant_set_bit() {
            let mut attacks = match piece_type {
                PieceType::Rook => {
                    rook_attacks(origin_index as usize, self.full_occupancy_bitboard)
                }
                PieceType::Bishop => {
                    bishop_attacks(origin_index as usize, self.full_occupancy_bitboard)
                }
                _ => queen_attacks(origin_index as usize, self.full_occupancy_bitboard),
            }
            .and(mask);

            while let Some(destination_index) = attacks.least_significant_set_bit() {
                moves[*total_moves] = Move::new(
                    origin_index as u16,
                    destination_index as u16,
                    if opposite_occupancy_bitboard.is_set(destination_index as u8) {
                        MoveType::Capture
                    } else {
                        MoveType::QuietMove
                    },
                );

                *total_moves += 1;

                attacks = attacks.unset_least_significant_set_bit();
            }

            piece_bitboard = piece_bitboard.unset_least_significant_set_bit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rook_available_moves() {
        let state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::WhiteRook {
                total_tracked_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 19);
        assert_eq!(total_tracked_captures, 2);
    }

    #[test]
    fn test_king_available_moves() {
        let state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::WhiteKing
                && player_move.move_type() == MoveType::QuietMove
            {
                total_tracked_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 5);
        assert_eq!(total_tracked_captures, 0);
    }

    #[test]
    fn test_queen_available_moves() {
        let state = State::from_fen_notation("q3k2r/8/8/8/8/8/8/R3K2R b KQq - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::BlackQueen {
                total_tracked_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 17);
        assert_eq!(total_tracked_captures, 2);
    }

    #[test]
    fn test_bishop_available_moves() {
        let state = State::from_fen_notation(
            "rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR w KQkq - 0 1",
        )
        .unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_rook_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::WhiteBishop {
                total_rook_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_rook_moves, 5);
        assert_eq!(total_tracked_captures, 0);
    }

    #[test]
    fn test_white_promotion_available_moves() {
        let state = State::from_fen_notation("1k6/P6k/8/8/8/8/8/K7 w - - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_promotions = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::WhitePawn {
                total_tracked_moves += 1;
                if player_move.is_promotion() {
                    total_tracked_promotions += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 8);
        assert_eq!(total_tracked_promotions, 8);
    }

    #[test]
    fn test_black_promotion_available_moves() {
        let state = State::from_fen_notation("k7/8/8/8/8/8/p7/1N5K b - - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_promotions = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::BlackPawn {
                total_tracked_moves += 1;
                if player_move.is_promotion() {
                    total_tracked_promotions += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 8);
        assert_eq!(total_tracked_promotions, 8);
    }

    #[test]
    fn test_white_pawn_single_push_available_moves() {
        let state = State::from_fen_notation(
            "rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR w KQkq - 0 1",
        )
        .unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::WhitePawn
                && player_move.move_type() == MoveType::QuietMove
            {
                total_tracked_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 7);
        assert_eq!(total_tracked_captures, 0);
    }

    #[test]
    fn test_black_pawn_single_push_available_moves() {
        let state = State::from_fen_notation(
            "rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1",
        )
        .unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::BlackPawn
                && player_move.move_type() == MoveType::QuietMove
            {
                total_tracked_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 7);
        assert_eq!(total_tracked_captures, 0);
    }

    #[test]
    fn test_white_pawn_double_push_available_moves() {
        let state = State::from_fen_notation(
            "rnbqkbnr/pp2pppp/8/3p4/3P4/2p5/PPP1PPPP/RNBQKBNR w KQkq - 0 1",
        )
        .unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::WhitePawn
                && player_move.move_type() == MoveType::DoublePawnPush
            {
                total_tracked_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 6);
        assert_eq!(total_tracked_captures, 0);
    }

    #[test]
    fn test_black_pawn_double_push_available_moves() {
        let state = State::from_fen_notation(
            "rnbqkbnr/ppp1pppp/2P5/3p4/3P4/8/PP2PPPP/RNBQKBNR b KQkq - 0 1",
        )
        .unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::BlackPawn
                && player_move.move_type() == MoveType::DoublePawnPush
            {
                total_tracked_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 6);
        assert_eq!(total_tracked_captures, 0);
    }

    #[test]
    fn test_white_pawn_en_passant_available_moves() {
        let state = State::from_fen_notation("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::WhitePawn
                && player_move.move_type() == MoveType::EnPassantCapture
            {
                total_tracked_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 1);
        assert_eq!(total_tracked_captures, 1);
    }

    #[test]
    fn test_black_pawn_en_passant_available_moves() {
        let state = State::from_fen_notation("4k3/8/8/3pP3/8/8/8/4K3 b - e4 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;
        let mut total_tracked_captures = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            if state.squares[player_move.origin_square() as usize] == Piece::BlackPawn
                && player_move.move_type() == MoveType::EnPassantCapture
            {
                total_tracked_moves += 1;
                if player_move.is_capture() {
                    total_tracked_captures += 1;
                }
            }
        }

        assert_eq!(total_tracked_moves, 1);
        assert_eq!(total_tracked_captures, 1);
    }

    #[test]
    fn test_white_castling_available_moves() {
        let state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            match player_move.move_type() {
                MoveType::KingSideCastle | MoveType::QueenSideCastle => {
                    total_tracked_moves += 1;
                }
                _ => {}
            }
        }

        assert_eq!(total_tracked_moves, 2);
    }

    #[test]
    fn test_black_castling_available_moves() {
        let state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            match player_move.move_type() {
                MoveType::KingSideCastle | MoveType::QueenSideCastle => {
                    total_tracked_moves += 1;
                }
                _ => {}
            }
        }

        assert_eq!(total_tracked_moves, 2);
    }

    #[test]
    fn test_initial_position_total_moves() {
        let state =
            State::from_fen_notation("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                .unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);

        assert_eq!(total_moves, 20);
    }

    #[test]
    fn test_position_with_castling_total_moves() {
        let state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);

        assert_eq!(total_moves, 26);
    }

    #[test]
    fn test_position_with_promotions_total_moves() {
        let state = State::from_fen_notation("8/P6k/8/8/8/8/8/K7 w - - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);

        assert_eq!(total_moves, 7);
    }

    #[test]
    fn test_position_with_en_passant_total_moves() {
        let state = State::from_fen_notation("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);

        assert_eq!(total_moves, 7);
    }

    #[test]
    fn test_blocked_white_castling_available_moves() {
        let state = State::from_fen_notation("r3kq1r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            match player_move.move_type() {
                MoveType::KingSideCastle | MoveType::QueenSideCastle => {
                    total_tracked_moves += 1;
                }
                _ => {}
            }
        }

        assert_eq!(total_tracked_moves, 1);
    }

    #[test]
    fn test_blocked_black_castling_available_moves() {
        let state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3KQ1R b KQkq - 0 1").unwrap();
        let mut moves = [Move::empty(); 256];
        let total_moves = state.calculate_moves(&mut moves, false);
        let mut total_tracked_moves = 0;

        for player_move in moves.iter_mut().take(total_moves) {
            match player_move.move_type() {
                MoveType::KingSideCastle | MoveType::QueenSideCastle => {
                    total_tracked_moves += 1;
                }
                _ => {}
            }
        }

        assert_eq!(total_tracked_moves, 1);
    }

    #[test]
    fn test_apply_move_with_black_en_passant() {
        // Initial position
        let mut state =
            State::from_fen_notation("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                .unwrap();
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 1);
        assert_eq!(state.allowed_castles, 15);
        assert!(state.white_playing);

        // White: e2 --> e4
        state.apply_move(Move::new(12, 28, MoveType::DoublePawnPush));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 1);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Black: e7 --> e5
        state.apply_move(Move::new(52, 36, MoveType::DoublePawnPush));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 2);
        assert_eq!(state.allowed_castles, 15);
        assert!(state.white_playing);

        // White: f2 --> f4
        state.apply_move(Move::new(13, 29, MoveType::DoublePawnPush));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 2);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Black: e5 --> f4
        state.apply_move(Move::new(36, 29, MoveType::Capture));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 3);
        assert_eq!(state.allowed_castles, 15);
        assert!(state.white_playing);

        // White: g2 --> g4
        state.apply_move(Move::new(14, 30, MoveType::DoublePawnPush));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 22);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 3);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Black: f4 --> g3
        state.apply_move(Move::new(29, 22, MoveType::EnPassantCapture));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 4);
        assert_eq!(state.allowed_castles, 15);
        assert!(state.white_playing);

        // White: g1 --> f3
        state.apply_move(Move::new(6, 21, MoveType::QuietMove));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 1);
        assert_eq!(state.full_move_number, 4);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Black: g3 --> g2
        state.apply_move(Move::new(22, 14, MoveType::QuietMove));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 5);
        assert_eq!(state.allowed_castles, 15);
        assert!(state.white_playing);

        // White: f1 --> d3
        state.apply_move(Move::new(5, 19, MoveType::QuietMove));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 1);
        assert_eq!(state.full_move_number, 5);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Checkpoint
        let current_fen = state.get_fen_notation();

        // Black: g2 --> h1
        let move_application =
            state.apply_move(Move::new(14, 7, MoveType::CaptureAndPromotionToQueen));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 6);
        assert_eq!(state.allowed_castles, 14);
        assert!(state.white_playing);

        // Unapply move
        state.unapply_move(move_application);
        assert_eq!(state.get_fen_notation(), current_fen);

        // Black: g2 --> h1
        state.apply_move(Move::new(14, 7, MoveType::CaptureAndPromotionToQueen));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 6);
        assert_eq!(state.allowed_castles, 14);
        assert!(state.white_playing);

        assert_eq!(
            state.get_fen_notation(),
            "rnbqkbnr/pppp1ppp/8/8/4P3/3B1N2/PPPP3P/RNBQK2q w Qkq - 0 6"
        );
    }

    #[test]
    fn test_apply_move_with_white_en_passant() {
        // Initial position
        let mut state =
            State::from_fen_notation("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                .unwrap();
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 1);
        assert_eq!(state.allowed_castles, 15);
        assert!(state.white_playing);

        // Checkpoint
        let current_fen = state.get_fen_notation();

        // White: e2 --> e4
        let move_application = state.apply_move(Move::new(12, 28, MoveType::DoublePawnPush));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 1);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Unapply move
        state.unapply_move(move_application);
        assert_eq!(state.get_fen_notation(), current_fen);

        // White: e2 --> e4
        state.apply_move(Move::new(12, 28, MoveType::DoublePawnPush));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 1);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Black: d7 --> d5
        state.apply_move(Move::new(51, 35, MoveType::DoublePawnPush));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 2);
        assert_eq!(state.allowed_castles, 15);
        assert!(state.white_playing);

        // White: e4 --> d5
        state.apply_move(Move::new(28, 35, MoveType::Capture));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 2);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Black: e7 --> e5
        state.apply_move(Move::new(52, 36, MoveType::DoublePawnPush));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 44);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 3);
        assert_eq!(state.allowed_castles, 15);
        assert!(state.white_playing);

        // Checkpoint
        let current_fen = state.get_fen_notation();

        // White: d5 --> e6
        let move_application = state.apply_move(Move::new(35, 44, MoveType::EnPassantCapture));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 3);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Unapply move
        state.unapply_move(move_application);
        assert_eq!(state.get_fen_notation(), current_fen);

        // White: d5 --> e6
        state.apply_move(Move::new(35, 44, MoveType::EnPassantCapture));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 0);
        assert_eq!(state.full_move_number, 3);
        assert_eq!(state.allowed_castles, 15);
        assert!(!state.white_playing);

        // Black: e8 --> e7
        state.apply_move(Move::new(60, 52, MoveType::QuietMove));
        assert!(state.are_bitboards_valid());
        assert_eq!(state.en_passant_index, 0);
        assert_eq!(state.half_move_clock, 1);
        assert_eq!(state.full_move_number, 4);
        assert_eq!(state.allowed_castles, 3);
        assert!(state.white_playing);

        assert_eq!(
            state.get_fen_notation(),
            "rnbq1bnr/ppp1kppp/4P3/8/8/8/PPPP1PPP/RNBQKBNR w KQ - 1 4"
        );
    }

    #[test]
    fn test_apply_move_with_white_king_side_castling() {
        let mut state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();

        let current_fen = state.get_fen_notation();
        let move_application = state.apply_move(Move::new(4, 6, MoveType::KingSideCastle));

        state.unapply_move(move_application);
        assert_eq!(state.get_fen_notation(), current_fen);

        state.apply_move(Move::new(4, 6, MoveType::KingSideCastle));

        assert_eq!(
            state.get_fen_notation(),
            "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1"
        );
    }

    #[test]
    fn test_apply_move_with_white_queen_side_castling() {
        let mut state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();

        let current_fen = state.get_fen_notation();
        let move_application = state.apply_move(Move::new(4, 2, MoveType::QueenSideCastle));

        state.unapply_move(move_application);
        assert_eq!(state.get_fen_notation(), current_fen);

        state.apply_move(Move::new(4, 2, MoveType::QueenSideCastle));

        assert_eq!(
            state.get_fen_notation(),
            "r3k2r/8/8/8/8/8/8/2KR3R b kq - 1 1"
        );
    }

    #[test]
    fn test_apply_move_with_black_king_side_castling() {
        let mut state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1").unwrap();

        let current_fen = state.get_fen_notation();
        let move_application = state.apply_move(Move::new(60, 62, MoveType::KingSideCastle));

        state.unapply_move(move_application);
        assert_eq!(state.get_fen_notation(), current_fen);

        state.apply_move(Move::new(60, 62, MoveType::KingSideCastle));

        assert_eq!(
            state.get_fen_notation(),
            "r4rk1/8/8/8/8/8/8/R3K2R w KQ - 1 2"
        );
    }

    #[test]
    fn test_apply_move_with_black_queen_side_castling() {
        let mut state = State::from_fen_notation("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1").unwrap();

        let current_fen = state.get_fen_notation();
        let move_application = state.apply_move(Move::new(60, 58, MoveType::QueenSideCastle));

        state.unapply_move(move_application);
        assert_eq!(state.get_fen_notation(), current_fen);

        state.apply_move(Move::new(60, 58, MoveType::QueenSideCastle));

        assert_eq!(
            state.get_fen_notation(),
            "2kr3r/8/8/8/8/8/8/R3K2R w KQ - 1 2"
        );
    }

    #[test]
    fn test_is_legal() {
        let mut state = State::from_fen_notation("4r1k1/8/8/8/4B3/8/8/4K3 w - - 0 1").unwrap();

        assert!(state.is_legal());

        state.apply_move(Move::new(28, 19, MoveType::QuietMove));

        assert!(!state.is_legal());
    }

    #[test]
    fn test_is_king_attacked_false() {
        let state = State::from_fen_notation("4k3/8/8/3r4/8/8/8/4K3 w - - 0 1").unwrap();

        assert!(!state.is_king_attacked());
    }

    #[test]
    fn test_is_king_attacked_true() {
        let state = State::from_fen_notation("4k3/8/8/4r3/8/8/8/4K3 w - - 0 1").unwrap();

        assert!(state.is_king_attacked());
    }

    #[test]
    fn test_zobrist_hash() {
        let final_state = State::from_fen_notation(
            "r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQ1RK1 b kq - 5 4",
        )
        .unwrap();
        let mut state =
            State::from_fen_notation("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                .unwrap();

        state.apply_move(Move::new(12, 28, MoveType::DoublePawnPush));
        state.apply_move(Move::new(52, 36, MoveType::DoublePawnPush));
        state.apply_move(Move::new(5, 26, MoveType::QuietMove));
        state.apply_move(Move::new(61, 34, MoveType::QuietMove));
        state.apply_move(Move::new(6, 21, MoveType::QuietMove));
        state.apply_move(Move::new(57, 42, MoveType::QuietMove));

        let previous_zobrist_hash = state.zobrist_hash;
        let move_application = state.apply_move(Move::new(4, 6, MoveType::KingSideCastle));
        state.unapply_move(move_application);

        assert_eq!(state.zobrist_hash, previous_zobrist_hash);

        state.apply_move(Move::new(4, 6, MoveType::KingSideCastle));

        assert_eq!(state.zobrist_hash, final_state.zobrist_hash);
    }

    #[test]
    fn test_draw() {
        let mut state =
            State::from_fen_notation("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                .unwrap();

        assert!(!state.is_repeated());
        state.apply_move(Move::new(6, 21, MoveType::QuietMove));
        assert!(!state.is_repeated());
        state.apply_move(Move::new(57, 42, MoveType::QuietMove));
        assert!(!state.is_repeated());
        state.apply_move(Move::new(21, 6, MoveType::QuietMove));
        assert!(!state.is_repeated());
        state.apply_move(Move::new(42, 57, MoveType::QuietMove));
        assert!(state.is_repeated());
    }
}
