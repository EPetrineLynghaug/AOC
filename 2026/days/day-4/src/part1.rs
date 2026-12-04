use crate::common::{parse_barcodes, shortest_period};

pub fn solution(input: &str) -> usize {
    let barcodes = parse_barcodes(input)
        .expect("Couldn't parse the barcodes")
        .1;

    barcodes
        .iter()
        .map(|barcode| shortest_period(barcode))
        .sum()
}
