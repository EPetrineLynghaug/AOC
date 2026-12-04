use crate::common::{count_ids, parse_ids};

pub fn solution(input: &str) -> u64 {
    let ids = parse_ids(input).expect("Couldn't parse the ids").1;

    /* Samme liste, men nå tar vi de tre siste: rev snur iteratoren */
    count_ids(ids)
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| id as u64)
        .product()
}
