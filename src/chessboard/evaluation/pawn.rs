use super::super::bitboard::Bitboard;

/// Calculates the masks for each file, which mask all the square in that
/// file and the two adjacent ones
const fn calculate_adjacent_file_masks() -> [Bitboard; 8] {
    let mut masks = [Bitboard::new(0); 8];
    let mut file = 0_u8;

    while file < 8 {
        let mut bitboard = Bitboard::new(0);
        let mut rank = 0_u8;

        while rank < 8 {
            if file > 0 {
                bitboard = bitboard.set(rank * 8 + file - 1);
            }
            if file < 7 {
                bitboard = bitboard.set(rank * 8 + file + 1);
            }

            rank += 1;
        }

        masks[file as usize] = bitboard;

        file += 1;
    }

    masks
}

/// Calculates the masks for each file, which mask all the square in that file
const fn calculate_file_masks() -> [Bitboard; 8] {
    let mut masks = [Bitboard::new(0); 8];
    let mut file = 0_u8;

    while file < 8 {
        let mut bitboard = Bitboard::new(0);
        let mut rank = 0_u8;

        while rank < 8 {
            bitboard = bitboard.set(rank * 8 + file);

            rank += 1;
        }

        masks[file as usize] = bitboard;

        file += 1;
    }

    masks
}

/// Calculates the masks for each square, which mask the squares in front of that square
const fn calculate_square_forward_masks() -> [Bitboard; 64] {
    let mut masks = [Bitboard::new(0); 64];
    let mut square = 0_u8;

    while square < 64 {
        let mut rank = (square >> 3) + 1;
        let file = square & 7;
        let mut bitboard = Bitboard::new(0);

        while rank < 8 {
            if file > 0 {
                bitboard = bitboard.set(rank * 8 + file - 1);
            }
            bitboard = bitboard.set(rank * 8 + file);
            if file < 7 {
                bitboard = bitboard.set(rank * 8 + file + 1);
            }

            rank += 1;
        }

        masks[square as usize] = bitboard;

        square += 1;
    }

    masks
}

/// Calculates the masks for each square, which mask the squares behind that square
const fn calculate_square_backward_masks() -> [Bitboard; 64] {
    let mut masks = [Bitboard::new(0); 64];
    let mut square = 0_u8;

    while square < 64 {
        let mut rank = (square >> 3).wrapping_sub(1);
        let file = square & 7;
        let mut bitboard = Bitboard::new(0);

        while rank < 8 {
            if file > 0 {
                bitboard = bitboard.set(rank * 8 + file - 1);
            }
            bitboard = bitboard.set(rank * 8 + file);
            if file < 7 {
                bitboard = bitboard.set(rank * 8 + file + 1);
            }

            rank = rank.wrapping_sub(1);
        }

        masks[square as usize] = bitboard;

        square += 1;
    }

    masks
}

static ADJACENT_FILE_MASKS: [Bitboard; 8] = calculate_adjacent_file_masks();
static FILE_MASKS: [Bitboard; 8] = calculate_file_masks();
static SQUARE_FORWARD_MASKS: [Bitboard; 64] = calculate_square_forward_masks();
static SQUARE_BACKWARD_MASKS: [Bitboard; 64] = calculate_square_backward_masks();

/// Evaluates the pawns of a state and returns a score
pub fn evaluate_pawns(
    pawn_occupancy: Bitboard,
    opposite_pawn_occupancy: Bitboard,
    white_side: bool,
) -> i16 {
    let mut score = 0_i16;
    let mut bitboard = pawn_occupancy;

    while let Some(square) = bitboard.least_significant_set_bit() {
        let rank = square >> 3;
        let file = square as usize & 7;

        let has_pawns_in_front = if white_side {
            pawn_occupancy
                .and(SQUARE_FORWARD_MASKS[square as usize])
                .and(FILE_MASKS[file])
                .value()
                != 0
        } else {
            pawn_occupancy
                .and(SQUARE_BACKWARD_MASKS[square as usize])
                .and(FILE_MASKS[file])
                .value()
                != 0
        };

        // Double pawns
        if !has_pawns_in_front {
            let total_pawns_in_file =
                pawn_occupancy.and(FILE_MASKS[file]).total_active_bits() as i16;
            score -= 20 * (total_pawns_in_file - 1);
        }

        // Isolated pawns
        if pawn_occupancy.and(ADJACENT_FILE_MASKS[file]).value() == 0 {
            score -= 10;
        }

        // Passed pawns
        if white_side
            && opposite_pawn_occupancy
                .and(SQUARE_FORWARD_MASKS[square as usize])
                .value()
                == 0
            && !has_pawns_in_front
        {
            score += 10 * rank as i16;
        } else if !white_side
            && opposite_pawn_occupancy
                .and(SQUARE_BACKWARD_MASKS[square as usize])
                .value()
                == 0
            && !has_pawns_in_front
        {
            score += 10 * (7 - rank) as i16;
        }

        bitboard = bitboard.unset_least_significant_set_bit();
    }

    score
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adjacent_file_masks() {
        assert_eq!(ADJACENT_FILE_MASKS[2].value(), 723401728380766730);
        assert_eq!(ADJACENT_FILE_MASKS[0].value(), 144680345676153346);
        assert_eq!(ADJACENT_FILE_MASKS[7].value(), 4629771061636907072);
    }

    #[test]
    fn test_file_masks() {
        assert_eq!(FILE_MASKS[2].value(), 289360691352306692);
    }

    #[test]
    fn test_square_forward_masks() {
        assert_eq!(SQUARE_FORWARD_MASKS[18].value(), 1012762419732152320);
    }

    #[test]
    fn test_square_backward_masks() {
        assert_eq!(SQUARE_BACKWARD_MASKS[18].value(), 3598);
    }

    #[test]
    fn test_double_pawn_score() {
        let pawn_occupancy = Bitboard::new(0).set(10).set(19).set(27).set(35);
        let opposite_pawn_occupancy = Bitboard::new(0).set(50).set(51).set(52);
        let score = evaluate_pawns(pawn_occupancy, opposite_pawn_occupancy, true);

        assert_eq!(score, -40);
    }

    #[test]
    fn test_isolated_pawn_score() {
        let pawn_occupancy = Bitboard::new(0).set(10).set(12);
        let opposite_pawn_occupancy = Bitboard::new(0).set(50).set(52);
        let score = evaluate_pawns(pawn_occupancy, opposite_pawn_occupancy, true);

        assert_eq!(score, -20);
    }

    #[test]
    fn test_passed_white_pawn_score() {
        let pawn_occupancy = Bitboard::new(0).set(18).set(11);
        let opposite_pawn_occupancy = Bitboard::new(0).set(52);
        let score = evaluate_pawns(pawn_occupancy, opposite_pawn_occupancy, true);

        assert_eq!(score, 20);
    }

    #[test]
    fn test_passed_white_pawn_with_double_pawn_score() {
        let pawn_occupancy = Bitboard::new(0).set(18).set(11).set(26);
        let opposite_pawn_occupancy = Bitboard::new(0).set(52);
        let score = evaluate_pawns(pawn_occupancy, opposite_pawn_occupancy, true);

        assert_eq!(score, 10);
    }

    #[test]
    fn test_passed_black_pawn_score() {
        let pawn_occupancy = Bitboard::new(0).set(42).set(43);
        let opposite_pawn_occupancy = Bitboard::new(0).set(12);
        let score = evaluate_pawns(pawn_occupancy, opposite_pawn_occupancy, false);

        assert_eq!(score, 20);
    }

    #[test]
    fn test_passed_black_pawn_with_double_pawn_score() {
        let pawn_occupancy = Bitboard::new(0).set(42).set(43).set(34);
        let opposite_pawn_occupancy = Bitboard::new(0).set(12);
        let score = evaluate_pawns(pawn_occupancy, opposite_pawn_occupancy, false);

        assert_eq!(score, 10);
    }
}
