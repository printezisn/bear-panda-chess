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
    pub fn points(self) -> i16 {
        match self {
            Self::Rook => 512,
            Self::Knight => 337,
            Self::Bishop => 365,
            Self::Queen => 1025,
            Self::Pawn => 94,
            Self::King => 0,
        }
    }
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
    /// The type associated with the piece
    pub fn piece_type(self) -> PieceType {
        unsafe { std::mem::transmute::<u8, PieceType>(self as u8 % 6) }
    }

    /// The points of the piece
    pub fn points(self) -> i16 {
        if self == Piece::Empty {
            return 0;
        }

        self.piece_type().points()
    }

    /// Returns a piece based on a type and the current player
    pub fn from_piece_type(piece_type: PieceType, white_playing: bool) -> Self {
        if white_playing {
            unsafe { std::mem::transmute::<u8, Self>(piece_type as u8) }
        } else {
            unsafe { std::mem::transmute::<u8, Self>(piece_type as u8 + 6) }
        }
    }
}
