use std::collections::{HashMap, HashSet};

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{self, newline},
    multi::separated_list1,
};

#[derive(Debug)]
pub struct Light {
    pub id: u32,
    pub connections: Vec<u32>,
}

fn parse_light(input: &str) -> IResult<&str, Light> {
    let (input, id) = complete::u32(input)?;
    let (input, _) = tag("-")(input)?;
    let (input, connections) = separated_list1(tag(","), complete::u32).parse(input)?;

    Ok((input, Light { id, connections }))
}

pub fn parse_lights(input: &str) -> IResult<&str, Vec<Light>> {
    let (input, lights) = separated_list1(newline, parse_light).parse(input)?;

    Ok((input, lights))
}

/* Ledningene går begge veier. Wiring holder alle naboene til hver lampe */
pub struct Wiring {
    neighbours: HashMap<u32, Vec<u32>>,
}

impl From<&[Light]> for Wiring {
    fn from(lights: &[Light]) -> Self {
        let mut neighbours: HashMap<u32, Vec<u32>> = HashMap::new();

        for light in lights {
            for other in &light.connections {
                neighbours.entry(light.id).or_default().push(*other);
                neighbours.entry(*other).or_default().push(light.id);
            }
        }

        Wiring { neighbours }
    }
}

impl Wiring {
    fn neighbours(&self, id: u32) -> &[u32] {
        &self.neighbours[&id]
    }

    /* Et hjørne har bare to naboer. Vi tar det med lavest id, så svaret alltid blir likt */
    fn corner(&self) -> u32 {
        *self
            .neighbours
            .iter()
            .filter(|(_, next)| next.len() == 2)
            .map(|(id, _)| id)
            .min()
            .expect("A grid always has a corner")
    }
}

/* Lampene lagt ut rad for rad */
pub struct Grid {
    pub rows: Vec<Vec<u32>>,
}

impl Grid {
    /* Første rad følger kanten fra et hjørne til neste hjørne (kantlamper har maks tre naboer).
    Hver neste rad er naboen under hver lampe: den eneste som ikke har fått plass ennå */
    pub fn build(wiring: &Wiring) -> Self {
        let corner = wiring.corner();
        let mut placed = HashSet::from([corner]);
        let mut first_row = vec![corner];

        loop {
            let current = *first_row.last().expect("The row is never empty");
            /* Raden er ferdig når vi står på neste hjørne */
            if first_row.len() > 1 && wiring.neighbours(current).len() == 2 {
                break;
            }
            let next = *wiring
                .neighbours(current)
                .iter()
                .find(|next| wiring.neighbours(**next).len() <= 3 && !placed.contains(*next))
                .expect("The edge continues to the next corner");
            placed.insert(next);
            first_row.push(next);
        }

        let size = first_row.len();
        let mut rows = vec![first_row];

        while rows.len() < size {
            let below = rows
                .last()
                .expect("The grid has at least one row")
                .iter()
                .map(|id| {
                    *wiring
                        .neighbours(*id)
                        .iter()
                        .find(|next| !placed.contains(*next))
                        .expect("Every light has one below it")
                })
                .collect::<Vec<u32>>();
            placed.extend(&below);
            rows.push(below);
        }

        Grid { rows }
    }

    pub fn middle(&self) -> u32 {
        let middle = self.rows.len() / 2;
        self.rows[middle][middle]
    }

    /* Hvor i rutenettet (rad, kolonne) lampa med denne id-en ligger */
    pub fn position(&self, id: u32) -> (i64, i64) {
        self.rows
            .iter()
            .enumerate()
            .find_map(|(row, lights)| {
                lights
                    .iter()
                    .position(|light| *light == id)
                    .map(|column| (row as i64, column as i64))
            })
            .expect("Every light is in the grid")
    }
}
