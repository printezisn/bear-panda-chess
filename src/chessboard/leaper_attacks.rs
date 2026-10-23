use super::bitboard::Bitboard;

/// For each square, it assumes that a knight is in that square and calculates all
/// the squares it can attack to. The bits representing those squares are set as active.
/// The function returns an array of bitboards, each indicating the knight attacks from
/// each of the 64 squares.
const fn calculate_knight_attacks() -> [Bitboard; 64] {
    let mut result = [Bitboard::new(0); 64];
    let mut index = 0;

    while index < 64 {
        let initial = Bitboard::new(1 << index);

        result[index] = Bitboard::new(0)
            .or(initial.shift_left().shift_left().shift_up())
            .or(initial.shift_left().shift_up().shift_up())
            .or(initial.shift_right().shift_up().shift_up())
            .or(initial.shift_right().shift_right().shift_up())
            .or(initial.shift_left().shift_left().shift_down())
            .or(initial.shift_left().shift_down().shift_down())
            .or(initial.shift_right().shift_down().shift_down())
            .or(initial.shift_right().shift_right().shift_down());

        index += 1;
    }

    result
}

/// For each square, it assumes that a king is in that square and calculates all
/// the squares it can attack to. The bits representing those squares are set as active.
/// The function returns an array of bitboards, each indicating the king attacks from
/// each of the 64 squares.
const fn calculate_king_attacks() -> [Bitboard; 64] {
    let mut result = [Bitboard::new(0); 64];
    let mut index = 0;

    while index < 64 {
        let initial = Bitboard::new(1 << index);

        result[index] = Bitboard::new(0)
            .or(initial.shift_left())
            .or(initial.shift_left().shift_up())
            .or(initial.shift_up())
            .or(initial.shift_right().shift_up())
            .or(initial.shift_right())
            .or(initial.shift_right().shift_down())
            .or(initial.shift_down())
            .or(initial.shift_left().shift_down());

        index += 1;
    }

    result
}

/// For each square, it assumes that a white pawn is in that square and calculates all
/// the squares it can attack to. The bits representing those squares are set as active.
/// The function returns an array of bitboards, each indicating the white pawn attacks from
/// each of the 64 squares.
const fn calculate_white_pawn_attacks() -> [Bitboard; 64] {
    let mut result = [Bitboard::new(0); 64];
    let mut index = 0;

    while index < 64 {
        let initial = Bitboard::new(1 << index);

        result[index] = Bitboard::new(0)
            .or(initial.shift_left().shift_up())
            .or(initial.shift_right().shift_up());

        index += 1;
    }

    result
}

// For each square, it assumes that a black pawn is in that square and calculates all
/// the squares it can attack to. The bits representing those squares are set as active.
/// The function returns an array of bitboards, each indicating the black pawn attacks from
/// each of the 64 squares.
const fn calculate_black_pawn_attacks() -> [Bitboard; 64] {
    let mut result = [Bitboard::new(0); 64];
    let mut index = 0;

    while index < 64 {
        let initial = Bitboard::new(1 << index);

        result[index] = Bitboard::new(0)
            .or(initial.shift_left().shift_down())
            .or(initial.shift_right().shift_down());

        index += 1;
    }

    result
}

pub static KNIGHT_ATTACKS: [Bitboard; 64] = calculate_knight_attacks();
pub static KING_ATTACKS: [Bitboard; 64] = calculate_king_attacks();
pub static WHITE_PAWN_ATTACKS: [Bitboard; 64] = calculate_white_pawn_attacks();
pub static BLACK_PAWN_ATTACKS: [Bitboard; 64] = calculate_black_pawn_attacks();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_knight_attacks_bottom_rank() {
        assert_eq!(KNIGHT_ATTACKS[1], Bitboard::new(329_728));
    }

    #[test]
    fn test_knight_attacks_middle_rank() {
        assert_eq!(KNIGHT_ATTACKS[28], Bitboard::new(44_272_527_353_856));
    }

    #[test]
    fn test_knight_attacks_top_rank() {
        assert_eq!(KNIGHT_ATTACKS[63], Bitboard::new(9_077_567_998_918_656));
    }

    #[test]
    fn test_knight_attacks_sum() {
        let mut total_attacks: u32 = 0;

        for bitboard in &KNIGHT_ATTACKS {
            total_attacks += bitboard.total_active_bits();
        }

        assert_eq!(total_attacks, 336);
    }

    #[test]
    fn test_king_attacks_bottom_rank() {
        assert_eq!(KING_ATTACKS[4], Bitboard::new(14376));
    }

    #[test]
    fn test_king_attacks_middle_rank() {
        assert_eq!(KING_ATTACKS[28], Bitboard::new(241_192_927_232));
    }

    #[test]
    fn test_king_attacks_top_rank() {
        assert_eq!(KING_ATTACKS[56], Bitboard::new(144_959_613_005_987_840));
    }

    #[test]
    fn test_king_attacks_sum() {
        let mut total_attacks: u32 = 0;

        for bitboard in &KING_ATTACKS {
            total_attacks += bitboard.total_active_bits();
        }

        assert_eq!(total_attacks, 420);
    }

    #[test]
    fn test_white_pawn_attacks() {
        assert_eq!(WHITE_PAWN_ATTACKS[28], Bitboard::new(171_798_691_840));
    }

    #[test]
    fn test_white_pawn_attacks_sum() {
        let mut total_attacks: u32 = 0;

        for bitboard in &WHITE_PAWN_ATTACKS {
            total_attacks += bitboard.total_active_bits();
        }

        assert_eq!(total_attacks, 98);
    }

    #[test]
    fn test_black_pawn_attacks() {
        assert_eq!(BLACK_PAWN_ATTACKS[28], Bitboard::new(2_621_440));
    }

    #[test]
    fn test_black_pawn_attacks_sum() {
        let mut total_attacks: u32 = 0;

        for bitboard in &BLACK_PAWN_ATTACKS {
            total_attacks += bitboard.total_active_bits();
        }

        assert_eq!(total_attacks, 98);
    }
}
