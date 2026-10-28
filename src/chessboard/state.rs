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
use super::piece::PieceColor;
use super::piece::PieceType;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Move {
    pub piece_in_origin: Piece,
    pub piece_in_destination: Piece,
    pub origin_index: u8,
    pub destination_index: u8,
}

impl Move {
    pub fn new() -> Self {
        Self {
            piece_in_origin: Piece::Empty,
            piece_in_destination: Piece::Empty,
            origin_index: 0,
            destination_index: 0,
        }
    }
}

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
    half_move_clock: u8,
    full_move_number: u8,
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

                let piece_index = state.squares[bit_index].index();
                let piece_color = state.squares[bit_index].color();

                state.piece_bitboard[piece_index] =
                    state.piece_bitboard[piece_index].set(bit_index as u8);

                state.full_occupancy_bitboard = state.full_occupancy_bitboard.set(bit_index as u8);
                match piece_color {
                    PieceColor::Black => {
                        state.black_occupancy_bitboard =
                            state.black_occupancy_bitboard.set(bit_index as u8);
                    }
                    PieceColor::White => {
                        state.white_occupancy_bitboard =
                            state.white_occupancy_bitboard.set(bit_index as u8);
                    }
                }
            }
        }

        Ok(state)
    }

    /// Returns the pieces per square
    pub fn squares(&self) -> &[Piece; 64] {
        &self.squares
    }

    /// Converts the state to fen notation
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

    // Calculates the valid moves for the current state in the chessboard
    pub fn calculate_moves(&self, moves: &mut [Move; 256]) -> usize {
        let mut total_moves: usize = 0;

        let (occupancy_bitboard, opposite_occupancy_dashboard) = if self.white_playing {
            (self.white_occupancy_bitboard, self.black_occupancy_bitboard)
        } else {
            (self.black_occupancy_bitboard, self.white_occupancy_bitboard)
        };

        // Calculates leaper attacks for knights.
        // The mask makes sure that the knights don't end up in already occupied squares
        // of the same color.
        self.calculate_leaper_attacks(
            moves,
            &mut total_moves,
            if self.white_playing {
                Piece::WhiteKnight
            } else {
                Piece::BlackKnight
            },
            &KNIGHT_ATTACKS,
            occupancy_bitboard.not(),
        );

        // Calculates leaper attacks for kings.
        // The mask makes sure that the kings don't end up in already occupied squares
        // of the same color.
        self.calculate_leaper_attacks(
            moves,
            &mut total_moves,
            if self.white_playing {
                Piece::WhiteKing
            } else {
                Piece::BlackKing
            },
            &KING_ATTACKS,
            occupancy_bitboard.not(),
        );

        // Calculates leaper attacks for pawns.
        // The mask makes sure that the pawns don't end up in already occupied squares
        // of the same color. Also, it makes sure that the pawns attack only if there is
        // a piece of the opposite color in the destination square.
        self.calculate_leaper_attacks(
            moves,
            &mut total_moves,
            if self.white_playing {
                Piece::WhitePawn
            } else {
                Piece::BlackPawn
            },
            if self.white_playing {
                &WHITE_PAWN_ATTACKS
            } else {
                &BLACK_PAWN_ATTACKS
            },
            opposite_occupancy_dashboard,
        );

        // Calculates sliding attacks for rooks.
        // The mask makes sure that the rooks don't end up in already occupied squares
        // of the same color.
        self.calculate_sliding_attacks(
            moves,
            &mut total_moves,
            if self.white_playing {
                Piece::WhiteRook
            } else {
                Piece::BlackRook
            },
            occupancy_bitboard.not(),
        );

        // Calculates sliding attacks for bishops.
        // The mask makes sure that the bishops don't end up in already occupied squares
        // of the same color.
        self.calculate_sliding_attacks(
            moves,
            &mut total_moves,
            if self.white_playing {
                Piece::WhiteBishop
            } else {
                Piece::BlackBishop
            },
            occupancy_bitboard.not(),
        );

        // Calculates sliding attacks for queens.
        // The mask makes sure that the queens don't end up in already occupied squares
        // of the same color.
        self.calculate_sliding_attacks(
            moves,
            &mut total_moves,
            if self.white_playing {
                Piece::WhiteQueen
            } else {
                Piece::BlackQueen
            },
            occupancy_bitboard.not(),
        );

        total_moves
    }

    /// Calculates the moveset for leaper attacks
    fn calculate_leaper_attacks(
        &self,
        moves: &mut [Move; 256],
        total_moves: &mut usize,
        piece: Piece,
        attack_bitboards: &[Bitboard; 64],
        mask: Bitboard,
    ) {
        let mut piece_bitboard = self.piece_bitboard[piece.index()];

        while let Some(origin_index) = piece_bitboard.least_significant_set_bit() {
            let mut attacks = attack_bitboards[origin_index as usize].and(mask);

            while let Some(destination_index) = attacks.least_significant_set_bit() {
                moves[*total_moves] = Move {
                    piece_in_origin: piece,
                    piece_in_destination: self.squares[destination_index as usize],
                    origin_index: origin_index as u8,
                    destination_index: destination_index as u8,
                };

                *total_moves += 1;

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
        piece: Piece,
        mask: Bitboard,
    ) {
        let mut piece_bitboard = self.piece_bitboard[piece.index()];

        while let Some(origin_index) = piece_bitboard.least_significant_set_bit() {
            let mut attacks = match piece.piece_type() {
                PieceType::Rook => {
                    rook_attacks(origin_index as usize, self.full_occupancy_bitboard)
                }
                PieceType::Bishop => {
                    bishop_attacks(origin_index as usize, self.full_occupancy_bitboard)
                }
                PieceType::Queen => {
                    queen_attacks(origin_index as usize, self.full_occupancy_bitboard)
                }
                _ => Bitboard::new(0),
            }
            .and(mask);

            while let Some(destination_index) = attacks.least_significant_set_bit() {
                moves[*total_moves] = Move {
                    piece_in_origin: piece,
                    piece_in_destination: self.squares[destination_index as usize],
                    origin_index: origin_index as u8,
                    destination_index: destination_index as u8,
                };

                *total_moves += 1;

                attacks = attacks.unset_least_significant_set_bit();
            }

            piece_bitboard = piece_bitboard.unset_least_significant_set_bit();
        }
    }
}
