use crate::common::{Board, parse_tiles};

pub fn solution(input: &str) -> u64 {
    let tiles = parse_tiles(input).expect("Couldn't parse the mainboard").1;

    let mut board = Board::from(tiles);
    assert!(board.deduce(), "The mainboard can't be repaired");
    board.print_time()
}
