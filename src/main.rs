mod bitboard;

fn print_bitboard(board: u64) {
    for row in (0..8).rev() {
        for col in 0..8 {
            let bit = row * 8 + col;

            print!("{}  ", if board & (1 << bit) == 0 { 0 } else { 1 });
        }

        println!();
    }
}

fn main() {}
