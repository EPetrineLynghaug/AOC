use std::collections::HashMap;

use nom::{
    IResult, Parser,
    character::{self, complete::newline},
    multi::separated_list0,
};

/* Hver linje er bare ett tall, så vi trenger ingen egen struct her */
pub fn parse_ids(input: &str) -> IResult<&str, Vec<u32>> {
    let (input, ids) = separated_list0(newline, character::complete::u32).parse(input)?;

    Ok((input, ids))
}

/* Teller hvor mange ganger hver id dukker opp, sortert med de vanligste først.
Brukes av både part1 og part2, så den bor her */
pub fn count_ids(ids: Vec<u32>) -> Vec<(u32, usize)> {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    ids.into_iter()
        .for_each(|id| *counts.entry(id).or_insert(0) += 1);

    let mut counts = counts.into_iter().collect::<Vec<(u32, usize)>>();
    counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    counts
}
