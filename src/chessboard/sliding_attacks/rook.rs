use rand::RngExt;

use super::super::bitboard::Bitboard;
use super::models::OccupancyAttacks;
use super::models::SquareMetadata;
use std::sync::LazyLock;

#[allow(clippy::unreadable_literal)]
static ROOK_MAGIC_NUMBERS: [u64; 64] = [
    4647717093930698784,
    4665733749509455937,
    5224193160472750209,
    4647723615919276160,
    828684323816364032,
    9295432121973800968,
    72063091609305124,
    108088869254080640,
    1266638469013633,
    648588783809208328,
    2392606023614600,
    5207355797014528,
    140771856483328,
    9288682955866368,
    4756927149494239536,
    288511852212846594,
    612490923716124676,
    4611827306745307136,
    1699845538594832,
    9223513324233199616,
    2252350710352256,
    1126449872372224,
    2449997779725976072,
    2306775408516236,
    633320845115428,
    576636675238658113,
    5188375471298969728,
    1724111542419520,
    1513213874995200384,
    73183511141949456,
    1227512455039680580,
    2323964068942069892,
    18297522770419908,
    432488638186536960,
    288547037656387584,
    5837369423031187456,
    3829326423781280768,
    72620561179615872,
    2392545900384512,
    612771026463359298,
    578782922480320521,
    4505936110567428,
    4629841862121881616,
    11538239838096523272,
    5190398609200316460,
    1735575980124274692,
    1143498132946954,
    144185986325807105,
    6953580089846046848,
    576755870348607744,
    4630421734682558592,
    297255169744699520,
    4612811935648350592,
    2882374269581137921,
    9570183637443072,
    586598872349039104,
    54606218634756642,
    70441760752138,
    225250524092456978,
    4621256202533224742,
    2533344717873669,
    9288711879524883,
    106813725347852,
    743097516769215490,
];

/// Calculates the rook square metadata for all squares
const fn calculate_rook_square_metadata() -> [SquareMetadata; 64] {
    let mut metadata = [SquareMetadata::new(); 64];
    let mut square = 0;

    while square < 64 {
        let rank = square >> 3;
        let file = square & 7;
        let mut bitboard = Bitboard::new(0);
        let mut index: usize = 1;

        while index < 7 {
            bitboard = bitboard
                .set((index * 8 + file) as u8)
                .set((rank * 8 + index) as u8);

            index += 1;
        }

        metadata[square].mask = bitboard.unset(square as u8);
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

static ROOK_SQUARE_METADATA: [SquareMetadata; 64] = calculate_rook_square_metadata();

/// Calculates the available attacks for a rook in a specific square and with
/// a specific occupancy
const fn calculate_rook_attacks_for_occupancy(square: usize, occupancy: Bitboard) -> Bitboard {
    let mut attacks = Bitboard::new(0);
    let mut temp_bitboard = Bitboard::new(1 << square).shift_left();

    // Adds all the left moves until a blocker is found
    while temp_bitboard.value() != 0 {
        attacks = attacks.or(temp_bitboard);

        if occupancy.and(temp_bitboard).value() != 0 {
            break;
        }

        temp_bitboard = temp_bitboard.shift_left();
    }

    // Adds all the right moves until a blocker is found
    temp_bitboard = Bitboard::new(1 << square).shift_right();
    while temp_bitboard.value() != 0 {
        attacks = attacks.or(temp_bitboard);

        if occupancy.and(temp_bitboard).value() != 0 {
            break;
        }

        temp_bitboard = temp_bitboard.shift_right();
    }

    // Adds all the up moves until a blocker is found
    temp_bitboard = Bitboard::new(1 << square).shift_up();
    while temp_bitboard.value() != 0 {
        attacks = attacks.or(temp_bitboard);

        if occupancy.and(temp_bitboard).value() != 0 {
            break;
        }

        temp_bitboard = temp_bitboard.shift_up();
    }

    // Adds all the down moves until a blocker is found
    temp_bitboard = Bitboard::new(1 << square).shift_down();
    while temp_bitboard.value() != 0 {
        attacks = attacks.or(temp_bitboard);

        if occupancy.and(temp_bitboard).value() != 0 {
            break;
        }

        temp_bitboard = temp_bitboard.shift_down();
    }

    attacks
}

/// Calculates the different rook attack combinations for a specific square
fn calculate_rook_attacks_for_square(
    attacks: &mut Vec<OccupancyAttacks>,
    square: usize,
    bitboard: Bitboard,
    run_index: usize,
) {
    // Each run is about a different square in the rook's available moves.
    // Let's take a rook at d4 as an example.
    //
    // run_index = 0 --> rank: 4, file: 0,
    // run_index = 1 --> rank: 4, file: 1,
    // ...
    // run_index = 7 --> rank: 4, file: 7,
    // run_index = 8 --> rank: 0, file: 4,
    // ...
    // run_index = 16 --> rank: 7, file: 4
    if run_index == 16 {
        attacks.push(OccupancyAttacks {
            occupancy: bitboard,
            attacks: calculate_rook_attacks_for_occupancy(square, bitboard),
        });

        return;
    }

    let is_horizontal_direction = run_index < 8;

    let rank = square >> 3;
    let file = square & 7;
    let (dest_rank, dest_file) = if is_horizontal_direction {
        (rank, run_index)
    } else {
        (run_index - 8, file)
    };
    let dest_square = dest_rank * 8 + dest_file;

    // The current square and the edge squares are ignored
    let is_skipped = dest_square == square
        || (is_horizontal_direction && (dest_file == 0 || dest_file == 7))
        || (!is_horizontal_direction && (dest_rank == 0 || dest_rank == 7));

    // The recursion considers 2 options. Either ignore the destination square or ignore it.
    calculate_rook_attacks_for_square(attacks, square, bitboard, run_index + 1);

    if !is_skipped {
        calculate_rook_attacks_for_square(
            attacks,
            square,
            bitboard.or(Bitboard::new(1 << dest_square)),
            run_index + 1,
        );
    }
}

/// Calculates the different rook attack combinations for all the available squares
fn calculate_rook_attacks() -> Vec<Bitboard> {
    let mut attacks = vec![Bitboard::new(0); 102_400];
    let mut square = 0;

    while square < 64 {
        let offset = ROOK_SQUARE_METADATA[square].offset;
        let shift = u32::from(64 - ROOK_SQUARE_METADATA[square].masked_bits);
        let mut occupancy_attacks = Vec::with_capacity(4096);

        calculate_rook_attacks_for_square(&mut occupancy_attacks, square, Bitboard::new(0), 0);

        for attack in &occupancy_attacks {
            let index = offset
                + attack
                    .occupancy
                    .value()
                    .wrapping_mul(ROOK_MAGIC_NUMBERS[square])
                    .wrapping_shr(shift) as usize;
            attacks[index] = attack.attacks;
        }

        square += 1;
    }

    attacks
}

static ROOK_ATTACKS: LazyLock<Vec<Bitboard>> = LazyLock::new(calculate_rook_attacks);

/// Returns the available attacks for a rook based on its square and global occupance in the chessboard
pub fn rook_attacks(square: usize, occupancy: Bitboard) -> Bitboard {
    let mask = occupancy.and(ROOK_SQUARE_METADATA[square].mask);
    let offset = ROOK_SQUARE_METADATA[square].offset;
    let shift = u32::from(64 - ROOK_SQUARE_METADATA[square].masked_bits);
    let index = offset
        + mask
            .value()
            .wrapping_mul(ROOK_MAGIC_NUMBERS[square])
            .wrapping_shr(shift) as usize;

    ROOK_ATTACKS[index]
}

/// Calculates magic numbers for rook sliding attacks
#[allow(dead_code)]
fn calculate_rook_magic_numbers() -> [u64; 64] {
    let mut magic_numbers = [0u64; 64];
    let mut rng = rand::rng();

    for square in 0..64 {
        let mut attacks = Vec::<OccupancyAttacks>::new();
        calculate_rook_attacks_for_square(&mut attacks, square, Bitboard::new(0), 0);

        loop {
            let magic_num: u64 = rng.random::<u64>() & rng.random::<u64>() & rng.random::<u64>();
            let mut set: [Option<Bitboard>; 4096] = [None; 4096];
            let mut success = true;

            for attack in &attacks {
                let index = (attack.occupancy.value().wrapping_mul(magic_num)
                    >> (64 - ROOK_SQUARE_METADATA[square].masked_bits))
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
    fn test_rook_attacks_middle_total() {
        let mut set = std::collections::HashSet::new();
        let start = ROOK_SQUARE_METADATA[27].offset;
        let end =
            ROOK_SQUARE_METADATA[27].offset + (1_usize << ROOK_SQUARE_METADATA[27].masked_bits);
        for i in start..end {
            let combination = ROOK_ATTACKS[i];
            set.insert(combination.value());
        }

        assert_eq!(set.len(), 144);
    }

    #[test]
    fn test_rook_attacks_corner_total() {
        let mut set = std::collections::HashSet::new();
        let start = ROOK_SQUARE_METADATA[0].offset;
        let end = ROOK_SQUARE_METADATA[0].offset + (1_usize << ROOK_SQUARE_METADATA[0].masked_bits);
        for i in start..end {
            let combination = ROOK_ATTACKS[i];
            set.insert(combination.value());
        }

        assert_eq!(set.len(), 49);
    }

    #[test]
    fn test_rook_square_metadata_middle_total() {
        assert_eq!(ROOK_SQUARE_METADATA[27].mask.value(), 2_260_632_246_683_648);
    }

    #[test]
    fn test_rook_square_metadata_corner_total() {
        assert_eq!(
            ROOK_SQUARE_METADATA[63].mask.value(),
            9_115_426_935_197_958_144
        );
    }

    #[test]
    fn test_all_rook_attacks_exhaustive() {
        for square in 0..64 {
            let mut attacks = Vec::with_capacity(4096);

            calculate_rook_attacks_for_square(&mut attacks, square, Bitboard::new(0), 0);

            for attack in attacks {
                let result = rook_attacks(square, attack.occupancy);

                assert_eq!(result, attack.attacks);
            }
        }
    }
}
