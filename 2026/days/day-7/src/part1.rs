use crate::common::{locate, parse_instructions};

pub fn solution(input: &str) -> String {
    let instructions = parse_instructions(input)
        .expect("Couldn't parse the instructions")
        .1;

    let shovel = locate(&instructions, "SHOVEL");
    format!("{},{}", shovel.x, shovel.y)
}
