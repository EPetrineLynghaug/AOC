use crate::common::parse_map;

pub fn solution(input: &str) -> usize {
    let map = parse_map(input).expect("Couldn't parse the map").1;
    let height = map.len();

    /* Et kvadrat finnes når to trær på samme rad har avstand size,
    og raden size lenger ned har trær i de samme to kolonnene */
    map.iter()
        .enumerate()
        .map(|(y, row)| {
            let trees = row
                .iter()
                .enumerate()
                .filter(|(_, tree)| **tree)
                .map(|(x, _)| x)
                .collect::<Vec<usize>>();

            trees
                .iter()
                .enumerate()
                .flat_map(|(i, left)| trees[i + 1..].iter().map(move |right| (*left, *right)))
                .filter(|(left, right)| {
                    let bottom = y + right - left;
                    bottom < height
                        && map[bottom].get(*left) == Some(&true)
                        && map[bottom].get(*right) == Some(&true)
                })
                .count()
        })
        .sum()
}
