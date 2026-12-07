use std::collections::HashSet;

use crate::common::parse_buttons;

pub fn solution(input: &str) -> u64 {
    let buttons = parse_buttons(input).expect("Couldn't parse the buttons").1;

    /* reached er alle tall vi har sett, frontier er tallene vi kom til med siste trykk */
    let mut reached = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..3 {
        frontier = frontier
            .iter()
            .flat_map(|display| buttons.iter().map(|button| button.press(*display)))
            .filter(|display| reached.insert(*display))
            .collect();
    }

    reached.into_iter().sum()
}
