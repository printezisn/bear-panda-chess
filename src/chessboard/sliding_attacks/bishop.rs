use rand::RngExt;

use super::super::bitboard::Bitboard;
use super::models::OccupancyAttacks;
use super::models::SquareMetadata;
use std::sync::LazyLock;

#[allow(clippy::unreadable_literal)]
static BISHOP_MAGIC_NUMBERS: [u64; 64] = [
    9012842976526464,
    3382132132087872,
    9584790390969486337,
    9242020325292510210,
    4657021363217760592,
    4756372961273970821,
    9835940785446551648,
    74912837419026,
    4824881172316416,
    36033199497152644,
    1730512589325090832,
    468589883250706450,
    9009407153152512,
    11825327280186458248,
    144269235685691524,
    1152932501879523333,
    127301593850709248,
    72620887656170520,
    581248094734737666,
    595601053137895490,
    1126043798740992,
    211278165967873,
    612630304000315648,
    291643399898073216,
    131853434941867328,
    9225632968307261568,
    5640497603315024,
    9015999794003976,
    567350181003776,
    9297824369382277648,
    9836992030176249104,
    4911387599672967680,
    2313728844252578311,
    287006900951040,
    4918145473808171532,
    4787275783733376,
    1126175053447424,
    13517473278337152,
    9297692580458283266,
    567369751603328,
    92332880784524304,
    9152420723171345,
    54073983061984264,
    291080448132514048,
    4511434000040449,
    1190093794826321984,
    1161930954428647714,
    1442283417290100224,
    1154076550431326216,
    143078302154752,
    1116859663360,
    150084445668400,
    288230445173735872,
    4611756946658230280,
    15582670356753809408,
    45037108687208450,
    432486615517044744,
    2341872373772452356,
    144255945361360896,
    144115188110066184,
    4432675865090,
    297380787907723526,
    9799841655296246787,
    37189898515546370,
];

/// Calculates the bishop square metadata for all squares
const fn calculate_bishop_square_metadata() -> [SquareMetadata; 64] {
    let mut metadata = [SquareMetadata::new(); 64];
    let mut square = 0;

    while square < 64 {
        let rank = square >> 3_usize;
        let file = square & 7_usize;
        let mut bitboard = Bitboard::new(0);

        // Set top left diagonal
        let mut next_rank: usize = rank + 1;
        let mut next_file: usize = file.wrapping_sub(1);
        while next_rank < 7 && next_file < 7 && next_rank > 0 && next_file > 0 {
            bitboard = bitboard.set((next_rank * 8 + next_file) as u8);

            next_rank += 1;
            next_file = next_file.wrapping_sub(1);
        }

        // Set top right diagonal
        next_rank = rank + 1;
        next_file = file + 1;
        while next_rank < 7 && next_file < 7 && next_rank > 0 && next_file > 0 {
            bitboard = bitboard.set((next_rank * 8 + next_file) as u8);

            next_rank += 1;
            next_file += 1;
        }

        // Set bottom left diagonal
        next_rank = rank.wrapping_sub(1);
        next_file = file.wrapping_sub(1);
        while next_rank < 7 && next_file < 7 && next_rank > 0 && next_file > 0 {
            bitboard = bitboard.set((next_rank * 8 + next_file) as u8);

            next_rank = next_rank.wrapping_sub(1);
            next_file = next_file.wrapping_sub(1);
        }

        // Set bottom right diagonal
        next_rank = rank.wrapping_sub(1);
        next_file = file + 1;
        while next_rank < 7 && next_file < 7 && next_rank > 0 && next_file > 0 {
            bitboard = bitboard.set((next_rank * 8 + next_file) as u8);

            next_rank = next_rank.wrapping_sub(1);
            next_file += 1;
        }

        metadata[square].mask = bitboard;
        metadata[square].offset = if square == 0 {
            0_usize
        } else {
            (1_usize << metadata[square - 1].masked_bits) + metadata[square - 1].offset
        };
        metadata[square].masked_bits = metadata[square].mask.total_active_bits() as u8;

        square += 1;
    }

    metadata
}

static BISHOP_SQUARE_METADATA: [SquareMetadata; 64] = calculate_bishop_square_metadata();

/// Calculates the available attacks for a bishop in a specific square and with
/// a specific occupancy
const fn calculate_bishop_attacks_for_occupancy(square: usize, occupancy: Bitboard) -> Bitboard {
    let mut attacks = Bitboard::new(0);

    // Adds all the top left moves until a blocker is found
    let mut temp_bitboard = Bitboard::new(1 << square).shift_up().shift_left();
    while temp_bitboard.value() != 0 {
        attacks = attacks.or(temp_bitboard);

        if occupancy.and(temp_bitboard).value() != 0 {
            break;
        }

        temp_bitboard = temp_bitboard.shift_up().shift_left();
    }

    // Adds all the top right moves until a blocker is found
    temp_bitboard = Bitboard::new(1 << square).shift_up().shift_right();
    while temp_bitboard.value() != 0 {
        attacks = attacks.or(temp_bitboard);

        if occupancy.and(temp_bitboard).value() != 0 {
            break;
        }

        temp_bitboard = temp_bitboard.shift_up().shift_right();
    }

    // Adds all the bottom left moves until a blocker is found
    temp_bitboard = Bitboard::new(1 << square).shift_down().shift_left();
    while temp_bitboard.value() != 0 {
        attacks = attacks.or(temp_bitboard);

        if occupancy.and(temp_bitboard).value() != 0 {
            break;
        }

        temp_bitboard = temp_bitboard.shift_down().shift_left();
    }

    // Adds all the bottom right moves until a blocker is found
    temp_bitboard = Bitboard::new(1 << square).shift_down().shift_right();
    while temp_bitboard.value() != 0 {
        attacks = attacks.or(temp_bitboard);

        if occupancy.and(temp_bitboard).value() != 0 {
            break;
        }

        temp_bitboard = temp_bitboard.shift_down().shift_right();
    }

    attacks
}

/// Calculates the different bishop attack combinations for a specific square
fn calculate_bishop_attacks_for_square(
    attacks: &mut Vec<OccupancyAttacks>,
    square: usize,
    bitboard: Bitboard,
    run_index: i8,
) {
    // Each run is about a different square in the bishop's available moves.
    // Let's take a bishop at d4 as an example (rank: 3, file: 3).
    //
    // run_index = 0 --> rank: 6, file: 0,
    // run_index = 1 --> rank: 5, file: 1,
    // run_index = 2 --> rank: 4, file: 2,
    // run_index = 3 --> rank: 3, file: 3,
    // run_index = 4 --> rank: 2, file: 4,
    // run_index = 5 --> rank: 1, file: 5,
    // run_index = 6 --> rank: 0, file: 6,
    // run_index = 7 --> rank: -1, file: 7,
    // ---
    // run_index = 8 --> rank: 0, file: 0,
    // run_index = 9 --> rank: 1, file: 1,
    // run_index = 10 --> rank: 2, file: 2,
    // run_index = 11 --> rank: 3, file: 3,
    // run_index = 12 --> rank: 4, file: 4,
    // run_index = 13 --> rank: 5, file: 5,
    // run_index = 14 --> rank: 6, file: 6,
    // run_index = 15 --> rank: 7, file: 7
    //
    // As you can see, sometimes rank and file may be out of bounds.
    // In these cases, the procedure must skip the run.
    if run_index == 16 {
        attacks.push(OccupancyAttacks {
            occupancy: bitboard,
            attacks: calculate_bishop_attacks_for_occupancy(square, bitboard),
        });

        return;
    }

    let is_bottom_right_direction = run_index < 8;

    let rank = square as i8 >> 3;
    let file = square as i8 & 7;
    let (dest_rank, dest_file) = if is_bottom_right_direction {
        (rank + file - run_index, run_index)
    } else {
        (rank - file + run_index - 8, run_index - 8)
    };
    let dest_square = dest_rank * 8 + dest_file;

    // The current square and the edge squares are ignored
    let is_skipped = dest_square == square as i8
        || dest_rank <= 0
        || dest_rank >= 7
        || dest_file <= 0
        || dest_file >= 7;

    // The recursion considers 2 options. Either ignore the destination square or ignore it.
    calculate_bishop_attacks_for_square(attacks, square, bitboard, run_index + 1);

    if !is_skipped {
        calculate_bishop_attacks_for_square(
            attacks,
            square,
            bitboard.or(Bitboard::new(1 << dest_square)),
            run_index + 1,
        );
    }
}

/// Calculates the different bishop attack combinations for all the available squares
fn calculate_bishop_attacks() -> Vec<Bitboard> {
    let mut attacks = vec![Bitboard::new(0); 5248];
    let mut square = 0;

    while square < 64 {
        let offset = BISHOP_SQUARE_METADATA[square].offset;
        let shift = u32::from(64 - BISHOP_SQUARE_METADATA[square].masked_bits);
        let mut occupancy_attacks = Vec::with_capacity(512);

        calculate_bishop_attacks_for_square(&mut occupancy_attacks, square, Bitboard::new(0), 0);

        for attack in &occupancy_attacks {
            let index = offset
                + attack
                    .occupancy
                    .value()
                    .wrapping_mul(BISHOP_MAGIC_NUMBERS[square])
                    .wrapping_shr(shift) as usize;
            attacks[index] = attack.attacks;
        }

        square += 1;
    }

    attacks
}

static BISHOP_ATTACKS: LazyLock<Vec<Bitboard>> = LazyLock::new(calculate_bishop_attacks);

/// Returns the available attacks for a bishop based on its square and global occupance in the chessboard
pub fn bishop_attacks(square: usize, occupancy: Bitboard) -> Bitboard {
    let mask = occupancy.and(BISHOP_SQUARE_METADATA[square].mask);
    let offset = BISHOP_SQUARE_METADATA[square].offset;
    let shift = u32::from(64 - BISHOP_SQUARE_METADATA[square].masked_bits);
    let index = offset
        + mask
            .value()
            .wrapping_mul(BISHOP_MAGIC_NUMBERS[square])
            .wrapping_shr(shift) as usize;

    BISHOP_ATTACKS[index]
}

/// Calculates magic numbers for bishop sliding attacks
#[allow(dead_code)]
fn calculate_bishop_magic_numbers() -> [u64; 64] {
    let mut magic_numbers = [0u64; 64];
    let mut rng = rand::rng();

    for square in 0..64 {
        let mut attacks = Vec::<OccupancyAttacks>::new();
        calculate_bishop_attacks_for_square(&mut attacks, square, Bitboard::new(0), 0);

        loop {
            let magic_num: u64 = rng.random::<u64>() & rng.random::<u64>() & rng.random::<u64>();
            let mut set: [Option<Bitboard>; 512] = [None; 512];
            let mut success = true;

            for attack in &attacks {
                let index = (attack.occupancy.value().wrapping_mul(magic_num)
                    >> (64 - BISHOP_SQUARE_METADATA[square].masked_bits))
                    as usize;
                if set[index].is_some() && set[index].unwrap() != attack.attacks {
                    success = false;
                    break;
                }

                set[index] = Some(attack.attacks);
            }

            if success {
                magic_numbers[square] = magic_num;
                break;
            }
        }
    }

    magic_numbers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bishop_attacks_middle_total() {
        let mut set = std::collections::HashSet::new();
        let start = BISHOP_SQUARE_METADATA[27].offset;
        let end =
            BISHOP_SQUARE_METADATA[27].offset + (1_usize << BISHOP_SQUARE_METADATA[27].masked_bits);
        for i in start..end {
            let combination = BISHOP_ATTACKS[i];
            set.insert(combination.value());
        }

        assert_eq!(set.len(), 108);
    }

    #[test]
    fn test_bishop_attacks_corner_total() {
        let mut set = std::collections::HashSet::new();
        let start = BISHOP_SQUARE_METADATA[0].offset;
        let end =
            BISHOP_SQUARE_METADATA[0].offset + (1_usize << BISHOP_SQUARE_METADATA[0].masked_bits);
        for i in start..end {
            let combination = BISHOP_ATTACKS[i];
            set.insert(combination.value());
        }

        assert_eq!(set.len(), 7);
    }

    #[test]
    fn test_bishop_square_metadata_middle_total() {
        assert_eq!(
            BISHOP_SQUARE_METADATA[27].mask.value(),
            18_051_867_805_491_712
        );
    }

    #[test]
    fn test_bishop_square_metadata_corner_total() {
        assert_eq!(
            BISHOP_SQUARE_METADATA[63].mask.value(),
            18_049_651_735_527_936
        );
    }

    #[test]
    fn test_all_bishop_attacks_exhaustive() {
        for square in 0..64 {
            let mut attacks = Vec::with_capacity(512);

            calculate_bishop_attacks_for_square(&mut attacks, square, Bitboard::new(0), 0);

            for attack in attacks {
                let result = bishop_attacks(square, attack.occupancy);

                assert_eq!(result, attack.attacks);
            }
        }
    }
}
