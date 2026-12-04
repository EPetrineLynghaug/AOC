use std::collections::HashSet;

use crate::common::parse_map;

pub fn solution(input: &str) -> usize {
    let map = parse_map(input).expect("Couldn't parse the map").1;

    /* Samler alle trærne som (x, y). HashSet gjør det raskt å sjekke om et punkt er et tre */
    let trees = map
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, tree)| **tree)
                .map(move |(x, _)| (x as i32, y as i32))
        })
        .collect::<HashSet<(i32, i32)>>();

    /* For hvert par trær (a, b) dreier vi kanten a -> b 90 grader.
    Finnes det trær i de to nye hjørnene, har vi et kvadrat.
    Hvert kvadrat har fire kanter som peker samme vei rundt, så vi finner det fire ganger */
    let found = trees
        .iter()
        .flat_map(|a| trees.iter().map(move |b| (a, b)))
        .filter(|(a, b)| a != b)
        .filter(|((ax, ay), (bx, by))| {
            let (dx, dy) = (bx - ax, by - ay);
            trees.contains(&(bx - dy, by + dx)) && trees.contains(&(ax - dy, ay + dx))
        })
        .count();

    found / 4
}
