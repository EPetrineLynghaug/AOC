use crate::common::{Grid, Wiring, parse_lights};

pub fn solution(input: &str) -> u32 {
    let lights = parse_lights(input).expect("Couldn't parse the lights").1;

    let wiring = Wiring::from(lights.as_slice());
    Grid::build(&wiring).middle()
}
