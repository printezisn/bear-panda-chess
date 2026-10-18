use crate::chessboard::piece::PieceColor;

use super::bitboard::Bitboard;
use super::fen::FenNotationError;
use super::fen::FenState;
use super::piece::Piece;

/// Represents a state in the chessboard
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
    pub fn from_fen_notation(fen_notation: &str) -> (Option<Self>, Option<FenNotationError>) {
        let mut state = Self::new();
        let (fen_state_option, error) = FenState::from_fen_notation(fen_notation);

        if !error.is_none() {
            return (None, error);
        }

        let fen_state = fen_state_option.unwrap();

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
                            state.black_occupancy_bitboard.set(bit_index as u8)
                    }
                    PieceColor::White => {
                        state.white_occupancy_bitboard =
                            state.white_occupancy_bitboard.set(bit_index as u8)
                    }
                }
            }
        }

        (Some(state), None)
    }

    /// Returns the pieces per square
    pub fn squares(&self) -> &[Piece; 64] {
        &self.squares
    }

    /// Converts the state to fen notation
    pub fn to_fen_notation(&self) -> String {
        FenState::to_fen_notation(FenState {
            squares: self.squares,
            white_playing: self.white_playing,
            allowed_castles: self.allowed_castles,
            en_passant_index: self.en_passant_index,
            half_move_clock: self.half_move_clock,
            full_move_number: self.full_move_number,
        })
    }
}
