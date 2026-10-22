#![allow(dead_code)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::too_many_lines)]

mod chessboard;

use chessboard::piece::Piece;
use chessboard::state::State;

fn print_bitboard(board: &[Piece; 64]) {
    for rank_index in (0..8).rev() {
        for file_index in 0..8 {
            let index = rank_index * 8 + file_index;

            let piece = match board[index] {
                Piece::BlackBishop => 'b',
                Piece::BlackKing => 'k',
                Piece::BlackKnight => 'n',
                Piece::BlackPawn => 'p',
                Piece::BlackQueen => 'q',
                Piece::BlackRook => 'r',
                Piece::WhiteBishop => 'B',
                Piece::WhiteKing => 'K',
                Piece::WhiteKnight => 'N',
                Piece::WhitePawn => 'P',
                Piece::WhiteQueen => 'Q',
                Piece::WhiteRook => 'R',
                Piece::Empty => 'E',
            };

            print!("{piece}  ");
        }

        println!();
    }
}

fn main() {
    let state =
        State::from_fen_notation("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    print_bitboard(state.clone().unwrap().squares());
    println!("{}", state.unwrap().get_fen_notation());
}
