use crate::chessboard::notation::index_to_algebraic_position;

use super::notation::algebraic_position_to_index;
use super::piece::Piece;

/// Indicates the error associated with a provided FEN notation
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FenNotationError {
    EmptyNotation,
    InvalidNumberOfComponents,
    InvalidPieceIndication,
    InvalidNumberOfFiles,
    InvalidNumberOfRanks,
    InvalidPlayerIndication,
    InvalidCastlingRights,
    InvalidEnPassantPosition,
    InvalidHalfMoveClock,
    InvalidFullMoveNumber,
}

/// Represents the state of a FEN notation.
///
/// * squares: Represents the board and which piece is in each square.
/// * white_playing: Indicates if the white player is playing or not.
/// * allowed_castles: Indicates which players can castle and at which side.
///                    The least significant bit indicate if the white player can castle
///                    on the king's side, the 2nd bit if the white player can castle on the
///                    queen's side, the 3rd bit if the black player can castle on the king's side
///                    and the 4th bit if the black player can castle on the queen's side.
///                    The rest of the bits are unused.
/// * en_passant_index: The index of the square where an en passant move is allowed (0-63).
/// * half_move_clock: How many moves have passed without a pawn movement or a capture.
/// * full_move_number: The number of moves so far. Incremented after the black player moves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FenState {
    pub squares: [Piece; 64],
    pub white_playing: bool,
    pub allowed_castles: u8,
    pub en_passant_index: u8,
    pub half_move_clock: u8,
    pub full_move_number: u8,
}

impl FenState {
    /// Converts a FEN notation to a state object
    pub fn from_fen_notation(notation: &str) -> (Option<Self>, Option<FenNotationError>) {
        // Return early if the notation is empty
        if notation.trim().is_empty() {
            return (None, Some(FenNotationError::EmptyNotation));
        }

        // Make sure that there are 6 components. Otherwise the notation is wrong
        let components: Vec<&str> = notation.trim().split(' ').collect();
        if components.len() != 6 {
            return (None, Some(FenNotationError::InvalidNumberOfComponents));
        }

        // Calculate the squares from the first component
        let mut squares = [Piece::Empty; 64];
        let mut rank_index = 7;

        let ranks = components[0].split('/');
        for rank in ranks {
            if rank_index > 7 {
                return (None, Some(FenNotationError::InvalidNumberOfRanks));
            }

            let mut file_index = 0;
            let files = rank.chars();

            for file in files {
                if file_index > 7 {
                    return (None, Some(FenNotationError::InvalidNumberOfFiles));
                }

                let index = rank_index * 8 + file_index as usize;

                match file {
                    '1'..='8' => {
                        file_index += file.to_digit(10).unwrap() - 1;
                        if file_index > 7 {
                            return (None, Some(FenNotationError::InvalidNumberOfFiles));
                        }
                    }
                    'r' => squares[index] = Piece::BlackRook,
                    'n' => squares[index] = Piece::BlackKnight,
                    'b' => squares[index] = Piece::BlackBishop,
                    'q' => squares[index] = Piece::BlackQueen,
                    'k' => squares[index] = Piece::BlackKing,
                    'p' => squares[index] = Piece::BlackPawn,
                    'R' => squares[index] = Piece::WhiteRook,
                    'N' => squares[index] = Piece::WhiteKnight,
                    'B' => squares[index] = Piece::WhiteBishop,
                    'Q' => squares[index] = Piece::WhiteQueen,
                    'K' => squares[index] = Piece::WhiteKing,
                    'P' => squares[index] = Piece::WhitePawn,
                    _ => {
                        return (None, Some(FenNotationError::InvalidPieceIndication));
                    }
                }

                file_index += 1;
            }

            if file_index != 8 {
                return (None, Some(FenNotationError::InvalidNumberOfFiles));
            }

            rank_index = rank_index.wrapping_sub(1);
        }

        if rank_index != (0 as usize).wrapping_sub(1) {
            return (None, Some(FenNotationError::InvalidNumberOfRanks));
        }

        // Calculate which player is playing from the 2nd component
        let mut white_playing = false;

        match components[1] {
            "w" => white_playing = true,
            "b" => {}
            _ => {
                return (None, Some(FenNotationError::InvalidPlayerIndication));
            }
        }

        // Calculate castling rights from the 3rd component
        if components[2].len() > 4 {
            return (None, Some(FenNotationError::InvalidCastlingRights));
        }

        let mut allowed_castles = 0;
        for right in components[2].chars() {
            match right {
                'K' => allowed_castles |= 1,
                'Q' => allowed_castles |= 2,
                'k' => allowed_castles |= 4,
                'q' => allowed_castles |= 8,
                '-' => {}
                _ => {
                    return (None, Some(FenNotationError::InvalidCastlingRights));
                }
            }
        }

        // Calculate the en passant square from the 4th component
        let mut en_passant_index = 0;

        match components[3] {
            "-" => {}
            _ => {
                let index_option = algebraic_position_to_index(components[3].as_bytes());
                match index_option {
                    Some(index) => en_passant_index = index,
                    _ => {
                        return (None, Some(FenNotationError::InvalidEnPassantPosition));
                    }
                }
            }
        }

        // Calculate the half move clock from the 5th component
        let half_move_clock: Result<u8, _> = components[4].parse();
        if half_move_clock.is_err() {
            return (None, Some(FenNotationError::InvalidHalfMoveClock));
        }

        // Calculate the full move number from the 6th component
        let full_move_number: Result<u8, _> = components[5].parse();
        if full_move_number.is_err() {
            return (None, Some(FenNotationError::InvalidFullMoveNumber));
        }

        (
            Some(FenState {
                squares,
                white_playing,
                allowed_castles,
                en_passant_index,
                half_move_clock: half_move_clock.unwrap(),
                full_move_number: full_move_number.unwrap(),
            }),
            None,
        )
    }

    /// Converts the state object to a FEN notation string
    pub fn to_fen_notation(self) -> String {
        let mut notation: String = String::new();
        let mut empty_spaces = 0;

        // Renders the squares
        for rank_index in (0..8).rev() {
            for file_index in (0..8) {
                let index = rank_index * 8 + file_index;

                if matches!(self.squares[index], Piece::Empty) {
                    empty_spaces += 1;
                    continue;
                }

                if empty_spaces > 0 {
                    notation.push_str(&empty_spaces.to_string());
                    empty_spaces = 0;
                }

                notation.push(match self.squares[index] {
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
                    _ => ' ',
                });
            }

            if empty_spaces > 0 {
                notation.push_str(&empty_spaces.to_string());
                empty_spaces = 0;
            }

            if rank_index > 0 {
                notation.push('/');
            }
        }

        // Renders the playing player
        notation.push(' ');
        notation.push(if self.white_playing { 'w' } else { 'b' });

        // Renders the castling rights
        notation.push(' ');
        if self.allowed_castles == 0 {
            notation.push('-');
        }
        if self.allowed_castles & 1 != 0 {
            notation.push('K');
        }
        if self.allowed_castles & 2 != 0 {
            notation.push('Q');
        }
        if self.allowed_castles & 4 != 0 {
            notation.push('k');
        }
        if self.allowed_castles & 8 != 0 {
            notation.push('q');
        }

        // Renders the en passant position
        notation.push(' ');
        if self.en_passant_index == 0 {
            notation.push('-');
        } else {
            notation.extend(index_to_algebraic_position(self.en_passant_index).unwrap());
        }

        // Renders the half move clock
        notation.push(' ');
        notation.extend(self.half_move_clock.to_string().chars());

        // Renders the full move number
        notation.push(' ');
        notation.extend(self.full_move_number.to_string().chars());

        notation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_fen_notation() {
        let (result, error) =
            FenState::from_fen_notation("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");

        let expectation = FenState {
            squares: [
                Piece::WhiteRook,
                Piece::WhiteKnight,
                Piece::WhiteBishop,
                Piece::WhiteQueen,
                Piece::WhiteKing,
                Piece::WhiteBishop,
                Piece::WhiteKnight,
                Piece::WhiteRook,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackRook,
                Piece::BlackKnight,
                Piece::BlackBishop,
                Piece::BlackQueen,
                Piece::BlackKing,
                Piece::BlackBishop,
                Piece::BlackKnight,
                Piece::BlackRook,
            ],
            white_playing: true,
            allowed_castles: 0xF,
            en_passant_index: 0,
            half_move_clock: 0,
            full_move_number: 1,
        };

        assert_eq!(error, None);
        assert_eq!(result, Some(expectation));
    }

    #[test]
    fn test_from_fen_notation_with_en_passant() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq e4 1 1",
        );

        let expectation = FenState {
            squares: [
                Piece::WhiteRook,
                Piece::WhiteKnight,
                Piece::WhiteBishop,
                Piece::WhiteQueen,
                Piece::WhiteKing,
                Piece::WhiteBishop,
                Piece::WhiteKnight,
                Piece::WhiteRook,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::Empty,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::WhitePawn,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackRook,
                Piece::BlackKnight,
                Piece::BlackBishop,
                Piece::BlackQueen,
                Piece::BlackKing,
                Piece::BlackBishop,
                Piece::BlackKnight,
                Piece::BlackRook,
            ],
            white_playing: false,
            allowed_castles: 0xF,
            en_passant_index: 28,
            half_move_clock: 1,
            full_move_number: 1,
        };

        assert_eq!(error, None);
        assert_eq!(result, Some(expectation));
    }

    #[test]
    fn test_from_fen_notation_with_empty_notation() {
        let (result, error) = FenState::from_fen_notation(" ");

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::EmptyNotation));
    }

    #[test]
    fn test_from_fen_notation_with_invalid_number_of_components() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq e4 1 1 5",
        );

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::InvalidNumberOfComponents));
    }

    #[test]
    fn test_from_fen_notation_with_invalid_piece_indication() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/pplppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq e4 1 1",
        );

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::InvalidPieceIndication));
    }

    #[test]
    fn test_from_fen_notation_with_invalid_number_of_ranks() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/pppppppp/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq e4 1 1",
        );

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::InvalidNumberOfRanks));
    }

    #[test]
    fn test_from_fen_notation_with_invalid_number_of_files() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/ppppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq e4 1 1",
        );

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::InvalidNumberOfFiles));
    }

    #[test]
    fn test_from_fen_notation_with_invalid_player_indication() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR - KQkq e4 1 1",
        );

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::InvalidPlayerIndication));
    }

    #[test]
    fn test_from_fen_notation_with_invalid_castling_rights() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkkq e4 1 1",
        );

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::InvalidCastlingRights));
    }

    #[test]
    fn test_from_fen_notation_with_invalid_en_passant_position() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq i4 1 1",
        );

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::InvalidEnPassantPosition));
    }

    #[test]
    fn test_from_fen_notation_with_invalid_half_move_clock() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq e4 - 1",
        );

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::InvalidHalfMoveClock));
    }

    #[test]
    fn test_from_fen_notation_with_invalid_full_move_number() {
        let (result, error) = FenState::from_fen_notation(
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq e4 0 -",
        );

        assert_eq!(result, None);
        assert_eq!(error, Some(FenNotationError::InvalidFullMoveNumber));
    }

    #[test]
    fn test_to_fen_notation() {
        let state = FenState {
            squares: [
                Piece::WhiteRook,
                Piece::WhiteKnight,
                Piece::WhiteBishop,
                Piece::WhiteQueen,
                Piece::WhiteKing,
                Piece::WhiteBishop,
                Piece::WhiteKnight,
                Piece::WhiteRook,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::Empty,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::WhitePawn,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::Empty,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackRook,
                Piece::BlackKnight,
                Piece::BlackBishop,
                Piece::BlackQueen,
                Piece::BlackKing,
                Piece::BlackBishop,
                Piece::BlackKnight,
                Piece::BlackRook,
            ],
            white_playing: false,
            allowed_castles: 0xF,
            en_passant_index: 28,
            half_move_clock: 1,
            full_move_number: 1,
        };

        let result = state.to_fen_notation();
        let expectation = "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq e4 1 1";

        assert_eq!(result, expectation);
    }
}
