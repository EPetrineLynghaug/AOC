use crate::common::{Pass, parse_pass};

const SECURITY_OFFSET: usize = 100_000_000_000_000;

pub fn solution(input: &str) -> String {
    let pass = parse_pass(input).expect("Couldn't parse the pass").1;

    Pass {
        start: pass.start + SECURITY_OFFSET,
        ..pass
    }
    .password()
}
