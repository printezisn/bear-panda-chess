const FILE_B_TO_H_MASK: u64 = 0xFEFE_FEFE_FEFE_FEFE;
const FILE_A_TO_G_MASK: u64 = 0x7F7F_7F7F_7F7F_7F7F;

/// Represents a chess board using a 64 bit unsigned integer.
/// Each bit represents a square in the board.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bitboard {
    board: u64,
}

impl Bitboard {
    pub const fn new(board: u64) -> Self {
        Self { board }
    }

    pub const fn value(self) -> u64 {
        self.board
    }

    /// Sets the bit at the given index in the bitboard.
    pub const fn set(self, index: u8) -> Self {
        Self {
            board: self.board | (1 << index),
        }
    }

    /// Tests if the bit at the given index is 1 or not.
    pub const fn is_set(self, index: u8) -> bool {
        self.board & (1 << index) != 0
    }

    /// Unsets the bit at the given index in the bitboard.
    pub const fn unset(self, index: u8) -> Self {
        Self {
            board: self.board & !(1 << index),
        }
    }

    /// Returns the index of the least significant set bit in the bitboard, or None if no bits are set.
    pub const fn least_significant_set_bit(self) -> Option<u32> {
        if self.board == 0 {
            return None;
        }

        Some(self.board.trailing_zeros())
    }

    /// Unsets the least significant bit
    pub const fn unset_least_significant_set_bit(self) -> Self {
        if self.board == 0 {
            return self;
        }

        Self {
            board: self.board & (self.board - 1),
        }
    }

    /// Returns the total number of active bits (set bits) in the bitboard.
    pub const fn total_active_bits(self) -> u32 {
        self.board.count_ones()
    }

    /// Shifts all bitboard pieces to the left, while applying a mask
    /// so that pieces which are already in the first file, are dropped.
    pub const fn shift_left(self) -> Self {
        Self {
            board: (self.board & FILE_B_TO_H_MASK) >> 1,
        }
    }

    /// Shifts all bitboard pieces diagonally left and up, while applying
    /// a mask so that pieces which are already in the first file, are dropped.
    #[allow(dead_code)]
    pub const fn shift_left_up(self) -> Self {
        Self {
            board: (self.board & FILE_B_TO_H_MASK) << 7,
        }
    }

    /// Shifts all bitboard pieces up
    pub const fn shift_up(self) -> Self {
        Self {
            board: self.board << 8,
        }
    }

    /// Shifts all bitboard pieces diagonally right and up, while applying
    /// a mask so that pieces which are already in the last file, are dropped.
    #[allow(dead_code)]
    pub const fn shift_right_up(self) -> Self {
        Self {
            board: (self.board & FILE_A_TO_G_MASK) << 9,
        }
    }

    /// Shifts all bitboard pieces to the right, while applying a mask
    /// so that pieces which are already in the last file, are dropped.
    pub const fn shift_right(self) -> Self {
        Self {
            board: (self.board & FILE_A_TO_G_MASK) << 1,
        }
    }

    /// Shifts all bitboard pieces diagonally right and down, while applying a mask
    /// so that pieces which are already in the last file, are dropped.
    #[allow(dead_code)]
    pub const fn shift_right_down(self) -> Self {
        Self {
            board: (self.board & FILE_A_TO_G_MASK) >> 7,
        }
    }

    /// Shifts all bitboard pieces down
    pub const fn shift_down(self) -> Self {
        Self {
            board: self.board >> 8,
        }
    }

    /// Shifts all bitboard pieces diagonally left and down, while applying a mask
    /// so that pieces which are already in the first file, are dropped.
    #[allow(dead_code)]
    pub const fn shift_left_down(self) -> Self {
        Self {
            board: (self.board & FILE_B_TO_H_MASK) >> 9,
        }
    }

    /// Performs a bitwise OR between this bitboard and another
    pub const fn or(self, other: Self) -> Self {
        Self {
            board: (self.board | other.value()),
        }
    }

    /// Performs a bitwise AND between this bitboard and another
    pub const fn and(self, other: Self) -> Self {
        Self {
            board: (self.board & other.value()),
        }
    }

    /// Performs a bitwise NOT
    pub const fn not(self) -> Self {
        Self { board: !self.board }
    }

    /// Prints the bitboard in a chessboard orientation
    #[allow(dead_code)]
    pub fn print(self) {
        for rank in (0..8).rev() {
            for file in 0..8 {
                let index = rank * 8 + file;

                print!("{}  ", u32::from(self.is_set(index)));
            }

            println!();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INITIAL_BOARD_ALL_PIECES_MASK: u64 = 0xFFFF_0000_0000_FFFF;

    #[test]
    fn test_set() {
        let bitboard = Bitboard::new(0);
        let result = bitboard.set(3).value();

        assert_eq!(result, 8);
    }

    #[test]
    fn test_unset() {
        let bitboard = Bitboard::new(0);
        let result = bitboard.set(3).unset(3).value();

        assert_eq!(result, 0);
    }

    #[test]
    fn test_is_set_true() {
        let bitboard = Bitboard::new(0);
        let result = bitboard.set(3).is_set(3);

        assert!(result);
    }

    #[test]
    fn test_is_set_false() {
        let bitboard = Bitboard::new(0);
        let result = bitboard.set(3).is_set(4);

        assert!(!result);
    }

    #[test]
    fn test_least_significant_set_bit() {
        let bitboard = Bitboard::new(12);
        let result = bitboard.least_significant_set_bit();

        assert_eq!(result.unwrap(), 2);
    }

    #[test]
    fn test_unset_least_significant_set_bit() {
        let bitboard = Bitboard::new(12);
        let result = bitboard.unset_least_significant_set_bit().value();

        assert_eq!(result, 8);
    }

    #[test]
    fn test_unset_least_significant_set_bit_zero() {
        let bitboard = Bitboard::new(0);
        let result = bitboard.unset_least_significant_set_bit().value();

        assert_eq!(result, 0);
    }

    #[test]
    fn test_total_active_bits() {
        let bitboard = Bitboard::new(12);
        let result = bitboard.total_active_bits();

        assert_eq!(result, 2);
    }

    #[test]
    fn test_shift_left() {
        let bitboard = Bitboard::new(INITIAL_BOARD_ALL_PIECES_MASK);
        let result = bitboard.shift_left().value();

        assert_eq!(result, 0x7F7F_0000_0000_7F7F);
    }

    #[test]
    fn test_shift_left_up() {
        let bitboard = Bitboard::new(INITIAL_BOARD_ALL_PIECES_MASK);
        let result = bitboard.shift_left_up().value();

        assert_eq!(result, 0x7F00_0000_007F_7F00);
    }

    #[test]
    fn test_shift_up() {
        let bitboard = Bitboard::new(INITIAL_BOARD_ALL_PIECES_MASK);
        let result = bitboard.shift_up().value();

        assert_eq!(result, 0xFF00_0000_00FF_FF00);
    }

    #[test]
    fn test_shift_right_up() {
        let bitboard = Bitboard::new(INITIAL_BOARD_ALL_PIECES_MASK);
        let result = bitboard.shift_right_up().value();

        assert_eq!(result, 0xFE00_0000_00FE_FE00);
    }

    #[test]
    fn test_shift_right() {
        let bitboard = Bitboard::new(INITIAL_BOARD_ALL_PIECES_MASK);
        let result = bitboard.shift_right().value();

        assert_eq!(result, 0xFEFE_0000_0000_FEFE);
    }

    #[test]
    fn test_shift_right_down() {
        let bitboard = Bitboard::new(INITIAL_BOARD_ALL_PIECES_MASK);
        let result = bitboard.shift_right_down().value();

        assert_eq!(result, 0x00FE_FE00_0000_00FE);
    }

    #[test]
    fn test_shift_down() {
        let bitboard = Bitboard::new(INITIAL_BOARD_ALL_PIECES_MASK);
        let result = bitboard.shift_down().value();

        assert_eq!(result, 0x00FF_FF00_0000_00FF);
    }

    #[test]
    fn test_left_down() {
        let bitboard = Bitboard::new(INITIAL_BOARD_ALL_PIECES_MASK);
        let result = bitboard.shift_left_down().value();

        assert_eq!(result, 0x007F_7F00_0000_007F);
    }

    #[test]
    fn test_or() {
        let bitboard_1 = Bitboard::new(1);
        let bitboard_2 = Bitboard::new(2);
        let result = bitboard_1.or(bitboard_2);

        assert_eq!(result.value(), 3);
    }

    #[test]
    fn test_and() {
        let bitboard_1 = Bitboard::new(1);
        let bitboard_2 = Bitboard::new(3);
        let result = bitboard_1.and(bitboard_2);

        assert_eq!(result.value(), 1);
    }

    #[test]
    fn test_not() {
        let bitboard = Bitboard::new(1);
        let result = bitboard.not();

        assert_eq!(result.value(), 18_446_744_073_709_551_614);
    }
}
