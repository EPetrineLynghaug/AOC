use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{self, alpha1, newline},
    sequence::{delimited, preceded},
};

#[derive(Debug)]
pub struct Pass<'a> {
    pub seed: &'a str,
    pub start: usize,
    pub length: usize,
}

pub fn parse_pass(input: &str) -> IResult<&str, Pass<'_>> {
    let (input, seed) = delimited(tag("Seed: "), alpha1, newline).parse(input)?;
    let (input, start) =
        delimited(tag("Password start: "), complete::usize, newline).parse(input)?;
    let (input, length) = preceded(tag("Password length: "), complete::usize).parse(input)?;

    Ok((
        input,
        Pass {
            seed,
            start,
            length,
        },
    ))
}

impl Pass<'_> {
    pub fn password(&self) -> String {
        (self.start - 1..self.start - 1 + self.length)
            .map(|position| self.letter(position))
            .collect()
    }

    fn letter(&self, mut position: usize) -> char {
        let seed = self.seed.as_bytes();

        while position >= seed.len() {
            let step = self.step_writing(position);
            let offset = position - self.length_before(step);
            position = 2 * step - 2 - offset;
        }

        seed[position] as char
    }

    fn length_before(&self, step: usize) -> usize {
        self.seed.len() + step * (step - 1) / 2
    }

    fn step_writing(&self, position: usize) -> usize {
        let mut step = (2 * (position - self.seed.len())).isqrt();
        while self.length_before(step + 1) <= position {
            step += 1;
        }
        while self.length_before(step) > position {
            step -= 1;
        }
        step
    }
}
