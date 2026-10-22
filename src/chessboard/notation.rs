/// Converts a position in algebraic notation (e.g. e4) to index (0-63)
pub fn algebraic_position_to_index(position: &[u8]) -> Option<u8> {
    if position.len() != 2 {
        return None;
    }

    let file: u8 = match position[0] {
        97 => 0,
        98 => 1,
        99 => 2,
        100 => 3,
        101 => 4,
        102 => 5,
        103 => 6,
        104 => 7,
        _ => 8,
    };

    if file == 8 {
        return None;
    }

    let rank: u8 = match position[1] {
        49 => 0,
        50 => 1,
        51 => 2,
        52 => 3,
        53 => 4,
        54 => 5,
        55 => 6,
        56 => 7,
        _ => 8,
    };

    if rank == 8 {
        return None;
    }

    Some(rank * 8 + file)
}

/// Converts an index (0-63) to a position in algebraic notation (e.g. e4)
pub fn index_to_algebraic_position(index: u8) -> Option<[char; 2]> {
    if index > 63 {
        return None;
    }

    let rank = char::from_digit(u32::from((index >> 3) + 1), 10).unwrap();
    let file = char::from_u32(u32::from(97 + (index & 7))).unwrap();

    Some([file, rank])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_algebraic_position_to_index_e4() {
        let index = algebraic_position_to_index("e4".as_bytes());

        assert_eq!(index, Some(28));
    }

    #[test]
    fn test_algebraic_position_to_index_h8() {
        let index = algebraic_position_to_index("h8".as_bytes());

        assert_eq!(index, Some(63));
    }

    #[test]
    fn test_algebraic_position_to_index_b1() {
        let index = algebraic_position_to_index("b1".as_bytes());

        assert_eq!(index, Some(1));
    }

    #[test]
    fn test_algebraic_position_to_index_c0() {
        let index = algebraic_position_to_index("c0".as_bytes());

        assert_eq!(index, None);
    }

    #[test]
    fn test_algebraic_position_to_index_i3() {
        let index = algebraic_position_to_index("i3".as_bytes());

        assert_eq!(index, None);
    }

    #[test]
    fn test_algebraic_position_to_index_invalid_length() {
        let index = algebraic_position_to_index("a11".as_bytes());

        assert_eq!(index, None);
    }

    #[test]
    fn test_index_to_algebraic_position_e4() {
        let position = index_to_algebraic_position(28);

        assert_eq!(position, Some(['e', '4']));
    }

    #[test]
    fn test_index_to_algebraic_position_h8() {
        let position = index_to_algebraic_position(63);

        assert_eq!(position, Some(['h', '8']));
    }

    #[test]
    fn test_index_to_algebraic_position_b1() {
        let position = index_to_algebraic_position(1);

        assert_eq!(position, Some(['b', '1']));
    }

    #[test]
    fn test_index_to_algebraic_position_invalid_index() {
        let position = index_to_algebraic_position(64);

        assert_eq!(position, None);
    }
}
