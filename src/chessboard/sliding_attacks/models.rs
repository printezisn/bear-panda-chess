use super::super::bitboard::Bitboard;

/// A pair of occupancy and their attacks
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct OccupancyAttacks {
    pub occupancy: Bitboard,
    pub attacks: Bitboard,
}

/// Contains metadata for a square, like its mask, etc.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct SquareMetadata {
    pub mask: Bitboard,
    pub offset: usize,
    pub masked_bits: u8,
}

impl SquareMetadata {
    pub const fn new() -> Self {
        Self {
            mask: Bitboard::new(0),
            offset: 0,
            masked_bits: 0,
        }
    }
}
