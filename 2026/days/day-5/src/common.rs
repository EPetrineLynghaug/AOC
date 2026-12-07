use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, char, digit1, space1},
    combinator::{map, value},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

/* Hver knapp på mikrobølgeovnen. Tallene vi bytter ut er tekst, fordi vi jobber med sifrene */
#[derive(Debug, Clone)]
pub enum Button {
    Append(String),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Oct,
    Backspace,
}

impl Button {
    /* Hva skjermen viser etter at vi har trykket på knappen */
    pub fn press(&self, display: u64) -> u64 {
        match self {
            Button::Append(digits) => match display {
                0 => digits.parse().expect("Digits are a number"),
                _ => format!("{display}{digits}")
                    .parse()
                    .expect("Digits are a number"),
            },
            Button::Multiply(factor) => display * factor,
            Button::Divide(divisor) => display / divisor,
            Button::Replace(from, to) => display
                .to_string()
                .replace(from.as_str(), to)
                .parse()
                .expect("Digits are a number"),
            /* {:o} skriver tallet i åttetallssystemet, og så leser vi sifrene som et vanlig tall */
            Button::Oct => format!("{display:o}")
                .parse()
                .expect("Octal digits are a number"),
            Button::Backspace => display / 10,
        }
    }
}

/* Rekkefølgen i alt betyr noe: Replace må prøves før Append, siden begge starter med siffer */
fn parse_button(input: &str) -> IResult<&str, Button> {
    delimited(
        char('['),
        alt((
            value(Button::Oct, tag("oct")),
            value(Button::Backspace, tag("bksp")),
            map(preceded(char('*'), complete::u64), Button::Multiply),
            map(preceded(char('/'), complete::u64), Button::Divide),
            map(
                separated_pair(digit1, tag("->"), digit1),
                |(from, to): (&str, &str)| Button::Replace(from.to_string(), to.to_string()),
            ),
            map(digit1, |digits: &str| Button::Append(digits.to_string())),
        )),
        char(']'),
    )
    .parse(input)
}

pub fn parse_buttons(input: &str) -> IResult<&str, Vec<Button>> {
    let (input, buttons) = separated_list1(space1, parse_button).parse(input)?;

    Ok((input, buttons))
}
