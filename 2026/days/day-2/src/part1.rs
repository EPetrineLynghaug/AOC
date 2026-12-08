use crate::common::parse_colors;

pub fn solution(input: &str) -> usize {
    let colors = parse_colors(input).expect("Couldn't parse the program").1;

    let mut position = 0;

    colors
        .into_iter()
        .map(|color| {
            let target = color as usize;

            let distance = (target + 5 - position) % 6 + 1;
            position = target;
            distance
        })
        .sum()
}
