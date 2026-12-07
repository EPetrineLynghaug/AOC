use std::collections::BTreeMap;

use num_rational::Rational64;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, alpha1, char, newline},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

/* De tre måtene en plass kan beskrives på */
#[derive(Debug)]
pub enum Rule<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

#[derive(Debug)]
pub struct Instruction<'a> {
    pub name: &'a str,
    pub rule: Rule<'a>,
}

/* nom sin i64 tar både + og - foran tallet */
fn parse_point(input: &str) -> IResult<&str, Point> {
    map(
        separated_pair(complete::i64, char(','), complete::i64),
        |(x, y)| Point { x, y },
    )
    .parse(input)
}

fn parse_rule(input: &str) -> IResult<&str, Rule<'_>> {
    alt((
        map(preceded(tag("at "), parse_point), Rule::At),
        map(
            separated_pair(parse_point, tag(" from "), alpha1),
            |(offset, from)| Rule::From(offset, from),
        ),
        map(
            preceded(
                tag("between "),
                separated_pair(alpha1, tag(" and "), alpha1),
            ),
            |(first, second)| Rule::Between(first, second),
        ),
    ))
    .parse(input)
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction<'_>> {
    let (input, name) = alpha1(input)?;
    let (input, _) = tag(" is ")(input)?;
    let (input, rule) = parse_rule(input)?;

    Ok((input, Instruction { name, rule }))
}

pub fn parse_instructions(input: &str) -> IResult<&str, Vec<Instruction<'_>>> {
    let (input, instructions) = separated_list1(newline, parse_instruction).parse(input)?;

    Ok((input, instructions))
}

/* En regel skrevet om til en likning: summen av koeffisient * plass = verdi.
x og y regnes hver for seg, men de har de samme koeffisientene.
Ratio er et eksakt brøktall, så halveringene i "between" blir aldri avrundet */
#[derive(Debug, Default)]
struct Equation<'a> {
    terms: BTreeMap<&'a str, Rational64>,
    value: (Rational64, Rational64),
}

impl<'a> From<&Instruction<'a>> for Equation<'a> {
    fn from(instruction: &Instruction<'a>) -> Self {
        let mut equation = Equation::default();
        let one = Rational64::ONE;

        match instruction.rule {
            /* name = point */
            Rule::At(point) => {
                equation.add(instruction.name, one);
                equation.value = point.into();
            }
            /* name - from = offset */
            Rule::From(offset, from) => {
                equation.add(instruction.name, one);
                equation.add(from, -one);
                equation.value = offset.into();
            }
            /* 2 * name - first - second = 0 */
            Rule::Between(first, second) => {
                equation.add(instruction.name, Rational64::from_integer(2));
                equation.add(first, -one);
                equation.add(second, -one);
            }
        }

        equation
    }
}

impl From<Point> for (Rational64, Rational64) {
    fn from(point: Point) -> Self {
        (point.x.into(), point.y.into())
    }
}

impl<'a> Equation<'a> {
    fn add(&mut self, name: &'a str, coefficient: Rational64) {
        let sum = *self.terms.entry(name).or_default() + coefficient;
        if sum == Rational64::ZERO {
            self.terms.remove(name);
        } else {
            self.terms.insert(name, sum);
        }
    }

    fn scale(&mut self, factor: Rational64) {
        self.terms
            .values_mut()
            .for_each(|coefficient| *coefficient *= factor);
        self.value.0 *= factor;
        self.value.1 *= factor;
    }

    /* Fjerner `name` fra likningen ved å trekke fra pivot-likningen, der `name` har koeffisient 1 */
    fn eliminate(&mut self, name: &str, pivot: &Equation<'a>) {
        let Some(&factor) = self.terms.get(name) else {
            return;
        };
        for (&other, &coefficient) in &pivot.terms {
            self.add(other, -factor * coefficient);
        }
        self.value.0 -= factor * pivot.value.0;
        self.value.1 -= factor * pivot.value.1;
    }

    /* Står det bare `name` igjen i likningen, er plassen funnet */
    fn solves(&self, name: &str) -> bool {
        self.terms.len() == 1 && self.terms.contains_key(name)
    }
}

/* Gauss-Jordan-eliminasjon: hver ny likning får alle kjente pivoter fjernet,
og så fjernes den nye pivoten fra alle de gamle. Likninger som blir tomme sa ingenting nytt.
Det holder ikke å bare følge reglene framover, noen plasser er bare bestemt av en løkke av regler */
pub fn locate(instructions: &[Instruction<'_>], target: &str) -> Point {
    let mut pivots: Vec<(&str, Equation<'_>)> = Vec::new();

    for instruction in instructions {
        let mut equation = Equation::from(instruction);
        for (name, pivot) in &pivots {
            equation.eliminate(name, pivot);
        }

        let Some((&name, &coefficient)) = equation.terms.first_key_value() else {
            continue;
        };
        equation.scale(coefficient.recip());

        for (_, other) in &mut pivots {
            other.eliminate(name, &equation);
        }
        pivots.push((name, equation));
    }

    let (x, y) = pivots
        .iter()
        .map(|(_, equation)| equation)
        .find(|equation| equation.solves(target))
        .unwrap_or_else(|| panic!("The instructions don't pin down {target}"))
        .value;
    assert!(
        x.is_integer() && y.is_integer(),
        "{target} landed between two coordinates"
    );

    Point {
        x: x.to_integer(),
        y: y.to_integer(),
    }
}
