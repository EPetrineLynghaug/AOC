use crate::common::parse_colors;

pub fn solution(input: &str) -> usize {
    let colors = parse_colors(input).expect("Couldn't parse the program").1;

    /* Vi trenger bare å vite hvor i mønsteret (0..6) roboten står, ikke hvor langt den har gått */
    let mut position = 0;

    colors
        .into_iter()
        .map(|color| {
            let target = color as usize;
            /* Alltid minst ett steg fram, maks seks (samme farge rundt hele mønsteret) */
            let distance = (target + 5 - position) % 6 + 1;
            position = target;
            distance
        })
        .sum()
}
