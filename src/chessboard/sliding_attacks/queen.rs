use super::super::bitboard::Bitboard;
use super::bishop::bishop_attacks;
use super::rook::rook_attacks;

/// Returns the available attacks for a queen based on its square and global occupance in the chessboard
pub fn queen_attacks(square: usize, occupancy: Bitboard) -> Bitboard {
    rook_attacks(square, occupancy).or(bishop_attacks(square, occupancy))
}
