use crate::common::parse_regions;

pub fn solution(input: &str) -> u64 {
    parse_regions(input)
        .expect("Couldn't parse the regions")
        .1
        .iter()
        .map(|region| u64::from(region.fewest_instructions()))
        .product()
}
