use super::piece::PieceType;

/// Converts a position in algebraic notation (e.g. e4) to index (0-63)
pub fn algebraic_position_to_index(position: &str) -> Option<u8> {
    if position.len() != 2 {
        return None;
    }

    let file: u8 = match position.chars().next() {
        Some('a') => 0,
        Some('b') => 1,
        Some('c') => 2,
        Some('d') => 3,
        Some('e') => 4,
        Some('f') => 5,
        Some('g') => 6,
        Some('h') => 7,
        _ => 8,
    };

    if file == 8 {
        return None;
    }

    let rank: u8 = match position.chars().nth(1) {
        Some('1') => 0,
        Some('2') => 1,
        Some('3') => 2,
        Some('4') => 3,
        Some('5') => 4,
        Some('6') => 5,
        Some('7') => 6,
        Some('8') => 7,
        _ => 8,
    };

    if rank == 8 {
        return None;
    }

    Some(rank * 8 + file)
}

/// Converts an index (0-63) to a position in algebraic notation (e.g. e4)
pub fn index_to_algebraic_position(index: u8) -> Option<String> {
    if index > 63 {
        return None;
    }

    let rank = char::from_digit(u32::from((index >> 3) + 1), 10).unwrap();
    let file = char::from_u32(u32::from(97 + (index & 7))).unwrap();

    let mut result = String::new();
    result.push(file);
    result.push(rank);

    Some(result)
}

/// Converts an algebraic move representation (e.g. e2e4) into indexes
pub fn algebraic_move_to_indexes(position: &str) -> Option<(u8, u8, PieceType)> {
    if position.len() != 4 && position.len() != 5 {
        return None;
    }

    let from = algebraic_position_to_index(&position[0..2]);
    let to = algebraic_position_to_index(&position[2..4]);
    if from.is_none() || to.is_none() {
        return None;
    }

    let promotion_piece_type = match position.chars().nth(4) {
        Some('q') => PieceType::Queen,
        Some('r') => PieceType::Rook,
        Some('n') => PieceType::Knight,
        _ => PieceType::Bishop,
    };

    Some((from.unwrap(), to.unwrap(), promotion_piece_type))
}

/// Converts indexes to an algebraic move (e.g. e2e4)
pub fn indexes_to_algebraic_move(
    from: u8,
    to: u8,
    is_promotion: bool,
    promotion_piece_type: PieceType,
) -> Option<String> {
    let mut result = String::new();

    result.push_str(index_to_algebraic_position(from)?.as_str());
    result.push_str(index_to_algebraic_position(to)?.as_str());
    result.push_str(if is_promotion {
        match promotion_piece_type {
            PieceType::Queen => "q",
            PieceType::Rook => "r",
            PieceType::Knight => "n",
            _ => "b",
        }
    } else {
        ""
    });

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_algebraic_position_to_index_e4() {
        let index = algebraic_position_to_index("e4");

        assert_eq!(index, Some(28));
    }

    #[test]
    fn test_algebraic_position_to_index_h8() {
        let index = algebraic_position_to_index("h8");

        assert_eq!(index, Some(63));
    }

    #[test]
    fn test_algebraic_position_to_index_b1() {
        let index = algebraic_position_to_index("b1");

        assert_eq!(index, Some(1));
    }

    #[test]
    fn test_algebraic_position_to_index_c0() {
        let index = algebraic_position_to_index("c0");

        assert_eq!(index, None);
    }

    #[test]
    fn test_algebraic_position_to_index_i3() {
        let index = algebraic_position_to_index("i3");

        assert_eq!(index, None);
    }

    #[test]
    fn test_algebraic_position_to_index_invalid_length() {
        let index = algebraic_position_to_index("a11");

        assert_eq!(index, None);
    }

    #[test]
    fn test_index_to_algebraic_position_e4() {
        let position = index_to_algebraic_position(28);

        assert_eq!(position, Some("e4".to_string()));
    }

    #[test]
    fn test_index_to_algebraic_position_h8() {
        let position = index_to_algebraic_position(63);

        assert_eq!(position, Some("h8".to_string()));
    }

    #[test]
    fn test_index_to_algebraic_position_b1() {
        let position = index_to_algebraic_position(1);

        assert_eq!(position, Some("b1".to_string()));
    }

    #[test]
    fn test_index_to_algebraic_position_invalid_index() {
        let position = index_to_algebraic_position(64);

        assert_eq!(position, None);
    }

    #[test]
    fn test_algebraic_move_to_indexes_simple_move() {
        if let Some((from, to, promotion_piece_type)) = algebraic_move_to_indexes("e2e4") {
            assert_eq!(from, 12);
            assert_eq!(to, 28);
            assert_eq!(promotion_piece_type, PieceType::Bishop);
        } else {
            panic!();
        }
    }

    #[test]
    fn test_algebraic_move_to_indexes_promotion() {
        if let Some((from, to, promotion_piece_type)) = algebraic_move_to_indexes("h7h8q") {
            assert_eq!(from, 55);
            assert_eq!(to, 63);
            assert_eq!(promotion_piece_type, PieceType::Queen);
        } else {
            panic!();
        }
    }

    #[test]
    fn test_algebraic_move_to_indexes_invalid() {
        let result = algebraic_move_to_indexes("j7j8");

        assert_eq!(result, None);
    }

    #[test]
    fn test_indexes_to_algebraic_move() {
        let result = indexes_to_algebraic_move(12, 28, false, PieceType::Bishop);

        assert_eq!(result, Some("e2e4".to_string()));
    }

    #[test]
    fn test_indexes_to_algebraic_move_promotion() {
        let result = indexes_to_algebraic_move(55, 63, true, PieceType::Rook);

        assert_eq!(result, Some("h7h8r".to_string()));
    }
}
