use crate::common::parse_pass;

pub fn solution(input: &str) -> String {
    parse_pass(input)
        .expect("Couldn't parse the pass")
        .1
        .password()
}
