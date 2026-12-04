use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, newline},
    combinator::value,
    multi::{many1, separated_list0},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

/* Option: Some(farge) når vi kan lese den, None når det står ? */
fn parse_color(input: &str) -> IResult<&str, Option<Color>> {
    alt((
        value(Some(Color::Red), char('r')),
        value(Some(Color::Orange), char('o')),
        value(Some(Color::Yellow), char('y')),
        value(Some(Color::Green), char('g')),
        value(Some(Color::Blue), char('b')),
        value(Some(Color::Violet), char('v')),
        value(None, char('?')),
    ))
    .parse(input)
}

pub fn parse_barcodes(input: &str) -> IResult<&str, Vec<Vec<Option<Color>>>> {
    let (input, barcodes) = separated_list0(newline, many1(parse_color)).parse(input)?;

    Ok((input, barcodes))
}

/* Printeren gjentar instruksjonene, så alle plasser med samme rest (index % period)
må ha samme farge. Spørsmålstegn passer med alt. */
pub fn fits(barcode: &[Option<Color>], period: usize) -> bool {
    let mut colors: Vec<Option<Color>> = vec![None; period];

    barcode.iter().enumerate().all(|(index, color)| {
        let Some(color) = color else {
            return true;
        };
        match colors[index % period] {
            Some(seen) => seen == *color,
            None => {
                colors[index % period] = Some(*color);
                true
            }
        }
    })
}

/* Korteste antall instruksjoner. Lengden på strekkoden virker alltid, så find finner alltid noe */
pub fn shortest_period(barcode: &[Option<Color>]) -> usize {
    (1..=barcode.len())
        .find(|period| fits(barcode, *period))
        .expect("A barcode always fits its own length")
}
