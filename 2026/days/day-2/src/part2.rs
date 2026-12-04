use crate::common::parse_colors;

/* Hvor langt roboten må gå fra position til neste waypoint med fargen target */
fn distance(position: usize, target: usize) -> usize {
    (target + 5 - position) % 6 + 1
}

pub fn solution(input: &str) -> usize {
    let colors = parse_colors(input).expect("Couldn't parse the program").1;

    /* Rekkefølgen spiller ingen rolle lenger, så vi trenger bare å telle hver farge */
    let mut counts = [0; 6];
    colors.iter().for_each(|color| counts[*color as usize] += 1);

    let mut position = 0;

    (0..colors.len())
        .map(|_| {
            /* Velger den fargen vi fortsatt har igjen som sender roboten lengst */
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
