/// Represents the type of piece
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum PieceType {
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
    Pawn,
}

/// Represents the piece color
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum PieceColor {
    White,
    Black,
}

/// Represents a piece. Combines piece type with color.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Piece {
    WhiteRook,
    WhiteKnight,
    WhiteBishop,
    WhiteQueen,
    WhiteKing,
    WhitePawn,
    BlackRook,
    BlackKnight,
    BlackBishop,
    BlackQueen,
    BlackKing,
    BlackPawn,
    Empty,
}

impl Piece {
    /// An index associated with the piece. Used to index arrays
    pub fn index(self) -> usize {
        match self {
            Self::WhiteRook => 0,
            Self::WhiteKnight => 1,
            Self::WhiteBishop => 2,
            Self::WhiteQueen => 3,
            Self::WhiteKing => 4,
            Self::WhitePawn => 5,
            Self::BlackRook => 6,
            Self::BlackKnight => 7,
            Self::BlackBishop => 8,
            Self::BlackQueen => 9,
            Self::BlackKing => 10,
            _ => 11,
        }
    }

    /// The color associated with the piece
    pub fn color(self) -> PieceColor {
        match self {
            Self::WhiteRook
            | Self::WhiteKnight
            | Self::WhiteBishop
            | Self::WhiteQueen
            | Self::WhiteKing
            | Self::WhitePawn => PieceColor::White,
            _ => PieceColor::Black,
        }
    }

    /// The type associated with the piece
    pub fn piece_type(self) -> PieceType {
        match self {
            Self::WhiteRook | Self::BlackRook => PieceType::Rook,
            Self::WhiteKnight | Self::BlackKnight => PieceType::Knight,
            Self::WhiteBishop | Self::BlackBishop => PieceType::Bishop,
            Self::WhiteQueen | Self::BlackQueen => PieceType::Queen,
            Self::WhiteKing | Self::BlackKing => PieceType::King,
            _ => PieceType::Pawn,
        }
    }
}
