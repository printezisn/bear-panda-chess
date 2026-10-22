/// Represents the type of piece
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
#[repr(u8)]
pub enum PieceColor {
    White,
    Black,
}

/// Represents a piece. Combines piece type with color.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
            Self::BlackPawn => 11,
            Self::Empty => panic!("Invalid piece has no index."),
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
            Self::BlackRook
            | Self::BlackKnight
            | Self::BlackBishop
            | Self::BlackQueen
            | Self::BlackKing
            | Self::BlackPawn => PieceColor::Black,
            Self::Empty => panic!("Invalid piece has no color."),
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
            Self::WhitePawn | Self::BlackPawn => PieceType::Pawn,
            Self::Empty => panic!("Invalid piece has no type."),
        }
    }
}
