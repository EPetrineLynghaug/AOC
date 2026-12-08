use std::collections::HashSet;

use crate::common::parse_map;

pub fn solution(input: &str) -> usize {
    let map = parse_map(input).expect("Couldn't parse the map").1;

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
