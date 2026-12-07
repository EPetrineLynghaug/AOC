use std::collections::HashSet;

use crate::common::parse_buttons;

/* Skjermen viser maks fire siffer */
const MAX_DISPLAY: u64 = 9999;

pub fn solution(input: &str) -> u64 {
    let buttons = parse_buttons(input).expect("Couldn't parse the buttons").1;

    /* Samme leting som i del 1, men vi fortsetter til vi ikke finner noe nytt.
    Et tall over fire siffer betyr at knappen ikke gjør noe, så det hopper vi over */
    let mut reached = HashSet::from([0]);
    let mut frontier = vec![0];

    while !frontier.is_empty() {
        frontier = frontier
            .iter()
            .flat_map(|display| buttons.iter().map(|button| button.press(*display)))
            .filter(|display| *display <= MAX_DISPLAY)
            .filter(|display| reached.insert(*display))
            .collect();
    }

    reached.into_iter().sum()
}
