use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, newline},
    combinator::value,
    multi::{many1, separated_list0},
};

fn parse_cell(input: &str) -> IResult<&str, bool> {
    alt((value(true, char('#')), value(false, char('.')))).parse(input)
}

fn parse_row(input: &str) -> IResult<&str, Vec<bool>> {
    many1(parse_cell).parse(input)
}

pub fn parse_map(input: &str) -> IResult<&str, Vec<Vec<bool>>> {
    let (input, map) = separated_list0(newline, parse_row).parse(input)?;

    Ok((input, map))
}
