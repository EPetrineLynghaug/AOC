use crate::common::{locate, parse_instructions};

/* Samme regler som i del 1, men nå leter vi etter X */
pub fn solution(input: &str) -> String {
    let instructions = parse_instructions(input)
        .expect("Couldn't parse the instructions")
        .1;

    let x = locate(&instructions, "X");
    format!("{},{}", x.x, x.y)
}
