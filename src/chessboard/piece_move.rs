use super::piece::Piece;
use super::piece::PieceType;

const CAPTURE_MASK: u16 = 1 << 14;
const PROMOTION_MASK: u16 = 1 << 15;
const PROMOTION_PIECE_MASK: u16 = (1 << 12) | (1 << 13);

/// Represents the type of move
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum MoveType {
    QuietMove,
    DoublePawnPush,
    KingSideCastle,
    QueenSideCastle,
    Capture,
    EnPassantCapture,
    PromotionToKnight,
    PromotionToBishop,
    PromotionToRook,
    PromotionToQueen,
    CaptureAndPromotionToKnight,
    CaptureAndPromotionToBishop,
    CaptureAndPromotionToRook,
    CaptureAndPromotionToQueen,
}

impl MoveType {
    /// Returns an integer representation of the move type
    pub fn value(self) -> u16 {
        match self {
            Self::QuietMove => 0,
            Self::DoublePawnPush => 1,
            Self::KingSideCastle => 2,
            Self::QueenSideCastle => 3,
            Self::Capture => 4,
            Self::EnPassantCapture => 5,
            Self::PromotionToKnight => 8,
            Self::PromotionToBishop => 9,
            Self::PromotionToRook => 10,
            Self::PromotionToQueen => 11,
            Self::CaptureAndPromotionToKnight => 12,
            Self::CaptureAndPromotionToBishop => 13,
            Self::CaptureAndPromotionToRook => 14,
            Self::CaptureAndPromotionToQueen => 15,
        }
    }

    /// Returns a move type based on an integer
    pub fn from_value(value: u16) -> Self {
        match value {
            0 => Self::QuietMove,
            1 => Self::DoublePawnPush,
            2 => Self::KingSideCastle,
            3 => Self::QueenSideCastle,
            4 => Self::Capture,
            5 => Self::EnPassantCapture,
            8 => Self::PromotionToKnight,
            9 => Self::PromotionToBishop,
            10 => Self::PromotionToRook,
            11 => Self::PromotionToQueen,
            12 => Self::CaptureAndPromotionToKnight,
            13 => Self::CaptureAndPromotionToBishop,
            14 => Self::CaptureAndPromotionToRook,
            _ => Self::CaptureAndPromotionToQueen,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct Move {
    value: u16,
}

impl Move {
    /// Creates an empty move
    pub fn empty() -> Self {
        Self { value: 0 }
    }

    /// Creates a move based on an origin square, a destination square and a move type
    pub fn new(origin_square: u16, destination_square: u16, move_type: MoveType) -> Self {
        Self {
            value: origin_square | (destination_square << 6) | (move_type.value() << 12),
        }
    }

    /// Returns the origin square of the move
    pub fn origin_square(self) -> u8 {
        (self.value & 63) as u8
    }

    /// Returns the destination square of the move
    pub fn destination_square(self) -> u8 {
        ((self.value >> 6) & 63) as u8
    }

    /// Returns the type of the move
    pub fn move_type(self) -> MoveType {
        MoveType::from_value(self.value >> 12)
    }

    /// Returns an indication if the move is a capture
    pub fn is_capture(self) -> bool {
        self.value & CAPTURE_MASK != 0
    }

    /// Returns an indication of the move is a promotion
    pub fn is_promotion(self) -> bool {
        self.value & PROMOTION_MASK != 0
    }

    /// Returns the promotion piece type in case of a promotion
    pub fn promotion_piece_type(self) -> PieceType {
        match self.value & PROMOTION_PIECE_MASK {
            0 => PieceType::Knight,
            4096 => PieceType::Bishop,
            8192 => PieceType::Rook,
            _ => PieceType::Queen,
        }
    }

    /// Prints the move
    #[allow(dead_code)]
    pub fn print(self) {
        println!(
            "origin = {}, destination = {}, move type = {:?}",
            self.origin_square(),
            self.destination_square(),
            self.move_type()
        );
    }
}

/// Metadata about the application of a specific move
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct MoveApplication {
    pub origin_square: u8,
    pub origin_piece: Piece,
    pub dest_square: u8,
    pub dest_piece: Piece,
    pub move_type: MoveType,
    pub previous_piece_square: u8,
    pub previous_piece: Piece,
    pub previous_allowed_castles: u8,
    pub previous_en_passant_index: u8,
    pub previous_half_move_clock: u16,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_move_conversion() {
        let piece_move = Move::new(15, 28, MoveType::Capture);

        assert_eq!(piece_move.origin_square(), 15);
        assert_eq!(piece_move.destination_square(), 28);
        assert_eq!(piece_move.move_type(), MoveType::Capture);
    }

    #[test]
    fn test_move_is_capture() {
        assert!(!Move::new(15, 28, MoveType::QuietMove).is_capture());
        assert!(!Move::new(15, 28, MoveType::DoublePawnPush).is_capture());
        assert!(!Move::new(15, 28, MoveType::KingSideCastle).is_capture());
        assert!(!Move::new(15, 28, MoveType::QueenSideCastle).is_capture());
        assert!(Move::new(15, 28, MoveType::Capture).is_capture());
        assert!(Move::new(15, 28, MoveType::EnPassantCapture).is_capture());
        assert!(!Move::new(15, 28, MoveType::PromotionToKnight).is_capture());
        assert!(!Move::new(15, 28, MoveType::PromotionToBishop).is_capture());
        assert!(!Move::new(15, 28, MoveType::PromotionToRook).is_capture());
        assert!(!Move::new(15, 28, MoveType::PromotionToQueen).is_capture());
        assert!(Move::new(15, 28, MoveType::CaptureAndPromotionToKnight).is_capture());
        assert!(Move::new(15, 28, MoveType::CaptureAndPromotionToBishop).is_capture());
        assert!(Move::new(15, 28, MoveType::CaptureAndPromotionToRook).is_capture());
        assert!(Move::new(15, 28, MoveType::CaptureAndPromotionToQueen).is_capture());
    }

    #[test]
    fn test_move_is_promotion() {
        assert!(!Move::new(15, 28, MoveType::QuietMove).is_promotion());
        assert!(!Move::new(15, 28, MoveType::DoublePawnPush).is_promotion());
        assert!(!Move::new(15, 28, MoveType::KingSideCastle).is_promotion());
        assert!(!Move::new(15, 28, MoveType::QueenSideCastle).is_promotion());
        assert!(!Move::new(15, 28, MoveType::Capture).is_promotion());
        assert!(!Move::new(15, 28, MoveType::EnPassantCapture).is_promotion());
        assert!(Move::new(15, 28, MoveType::PromotionToKnight).is_promotion());
        assert!(Move::new(15, 28, MoveType::PromotionToBishop).is_promotion());
        assert!(Move::new(15, 28, MoveType::PromotionToRook).is_promotion());
        assert!(Move::new(15, 28, MoveType::PromotionToQueen).is_promotion());
        assert!(Move::new(15, 28, MoveType::CaptureAndPromotionToKnight).is_promotion());
        assert!(Move::new(15, 28, MoveType::CaptureAndPromotionToBishop).is_promotion());
        assert!(Move::new(15, 28, MoveType::CaptureAndPromotionToRook).is_promotion());
        assert!(Move::new(15, 28, MoveType::CaptureAndPromotionToQueen).is_promotion());
    }

    #[test]
    fn test_move_promotion_piece_type() {
        assert_eq!(
            Move::new(15, 28, MoveType::PromotionToKnight).promotion_piece_type(),
            PieceType::Knight
        );
        assert_eq!(
            Move::new(15, 28, MoveType::CaptureAndPromotionToKnight).promotion_piece_type(),
            PieceType::Knight
        );
        assert_eq!(
            Move::new(15, 28, MoveType::PromotionToBishop).promotion_piece_type(),
            PieceType::Bishop
        );
        assert_eq!(
            Move::new(15, 28, MoveType::CaptureAndPromotionToBishop).promotion_piece_type(),
            PieceType::Bishop
        );
        assert_eq!(
            Move::new(15, 28, MoveType::PromotionToRook).promotion_piece_type(),
            PieceType::Rook
        );
        assert_eq!(
            Move::new(15, 28, MoveType::CaptureAndPromotionToRook).promotion_piece_type(),
            PieceType::Rook
        );
        assert_eq!(
            Move::new(15, 28, MoveType::PromotionToQueen).promotion_piece_type(),
            PieceType::Queen
        );
        assert_eq!(
            Move::new(15, 28, MoveType::CaptureAndPromotionToQueen).promotion_piece_type(),
            PieceType::Queen
        );
    }
}
