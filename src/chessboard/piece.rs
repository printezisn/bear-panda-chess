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

impl PieceType {
    /// The points of the piece type
    pub fn points(self) -> u8 {
        match self {
            Self::Rook => 5,
            Self::Knight | Self::Bishop => 3,
            Self::Queen => 9,
            Self::Pawn => 1,
            Self::King => 0,
        }
    }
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

    /// The points of the piece
    pub fn points(self) -> u8 {
        if self == Piece::Empty {
            return 0;
        }

        self.piece_type().points()
    }

    /// Returns a piece based on a type and the current player
    pub fn from_piece_type(piece_type: PieceType, white_playing: bool) -> Self {
        if white_playing {
            match piece_type {
                PieceType::Pawn => Piece::WhitePawn,
                PieceType::Knight => Piece::WhiteKnight,
                PieceType::Bishop => Piece::WhiteBishop,
                PieceType::Rook => Piece::WhiteRook,
                PieceType::Queen => Piece::WhiteQueen,
                PieceType::King => Piece::WhiteKing,
            }
        } else {
            match piece_type {
                PieceType::Pawn => Piece::BlackPawn,
                PieceType::Knight => Piece::BlackKnight,
                PieceType::Bishop => Piece::BlackBishop,
                PieceType::Rook => Piece::BlackRook,
                PieceType::Queen => Piece::BlackQueen,
                PieceType::King => Piece::BlackKing,
            }
        }
    }
}
