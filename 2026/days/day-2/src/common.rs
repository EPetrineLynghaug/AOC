use nom::{
    IResult, Parser, branch::alt, character::complete::char, combinator::value, multi::many0,
};

#[derive(Debug, Clone, Copy)]
pub enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

fn parse_color(input: &str) -> IResult<&str, Color> {
    alt((
        value(Color::Red, char('r')),
        value(Color::Orange, char('o')),
        value(Color::Yellow, char('y')),
        value(Color::Green, char('g')),
        value(Color::Blue, char('b')),
        value(Color::Violet, char('v')),
    ))
    .parse(input)
}

pub fn parse_colors(input: &str) -> IResult<&str, Vec<Color>> {
    let (input, colors) = many0(parse_color).parse(input)?;

    Ok((input, colors))
}
