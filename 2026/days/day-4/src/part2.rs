use crate::common::{Color, parse_barcodes, shortest_period};

pub fn solution(input: &str) -> usize {
    let barcodes = parse_barcodes(input)
        .expect("Couldn't parse the barcodes")
        .1;

    /* Linjeskiftene skulle aldri vært der: concat limer alle linjene sammen til én lang strekkode */
    let barcode: Vec<Option<Color>> = barcodes.concat();

    shortest_period(&barcode)
}
