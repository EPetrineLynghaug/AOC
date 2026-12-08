use crate::common::parse_colors;

fn distance(position: usize, target: usize) -> usize {
    (target + 5 - position) % 6 + 1
}

pub fn solution(input: &str) -> usize {
    let colors = parse_colors(input).expect("Couldn't parse the program").1;

    let mut counts = [0; 6];
    colors.iter().for_each(|color| counts[*color as usize] += 1);

    let mut position = 0;

    (0..colors.len())
        .map(|_| {
            let target = (0..6)
                .filter(|color| counts[*color] > 0)
                .max_by_key(|color| distance(position, *color))
                .expect("There is always a color left");

            counts[target] -= 1;
            let steps = distance(position, target);
            position = target;
            steps
        })
        .sum()
}
