use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, newline},
    combinator::value,
    multi::{many1, separated_list1},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Crystal,
    Path,
    Robot,
    Shelter,
}

fn parse_tile(input: &str) -> IResult<&str, Tile> {
    alt((
        value(Tile::Crystal, char('#')),
        value(Tile::Path, char('.')),
        value(Tile::Robot, char('@')),
        value(Tile::Shelter, char('S')),
    ))
    .parse(input)
}

fn parse_region(input: &str) -> IResult<&str, Region> {
    let (input, tiles) = separated_list1(newline, many1(parse_tile)).parse(input)?;

    Ok((input, Region::from(tiles)))
}

pub fn parse_regions(input: &str) -> IResult<&str, Vec<Region>> {
    separated_list1(tag("\n\n"), parse_region).parse(input)
}

type Position = (usize, usize);

#[derive(Debug, Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    fn step(self, (row, column): Position) -> Option<Position> {
        match self {
            Direction::Up => Some((row.checked_sub(1)?, column)),
            Direction::Down => Some((row + 1, column)),
            Direction::Left => Some((row, column.checked_sub(1)?)),
            Direction::Right => Some((row, column + 1)),
        }
    }
}

#[derive(Debug)]
pub struct Region {
    tiles: Vec<Vec<Tile>>,
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

impl From<Vec<Vec<Tile>>> for Region {
    fn from(tiles: Vec<Vec<Tile>>) -> Self {
        let positions_of = |wanted: Tile| -> Vec<Position> {
            tiles
                .iter()
                .enumerate()
                .flat_map(|(row, line)| {
                    line.iter()
                        .enumerate()
                        .filter(move |(_, tile)| **tile == wanted)
                        .map(move |(column, _)| (row, column))
                })
                .collect()
        };
        let robots = positions_of(Tile::Robot);
        let shelters = positions_of(Tile::Shelter);

        Region {
            tiles,
            robots,
            shelters,
        }
    }
}

impl Region {
    fn is_open(&self, (row, column): Position) -> bool {
        self.tiles
            .get(row)
            .and_then(|line| line.get(column))
            .is_some_and(|tile| *tile != Tile::Crystal)
    }

    fn step(&self, position: Position, direction: Direction) -> Position {
        direction
            .step(position)
            .filter(|next| self.is_open(*next))
            .unwrap_or(position)
    }

    fn distances_from(&self, starts: &[Position]) -> HashMap<Position, u32> {
        let mut distances: HashMap<Position, u32> =
            starts.iter().map(|start| (*start, 0)).collect();
        let mut queue: VecDeque<Position> = starts.iter().copied().collect();

        while let Some(position) = queue.pop_front() {
            let distance = distances[&position] + 1;
            for direction in Direction::ALL {
                let next = self.step(position, direction);
                distances.entry(next).or_insert_with(|| {
                    queue.push_back(next);
                    distance
                });
            }
        }

        distances
    }

    pub fn fewest_instructions(&self) -> u32 {
        let distances: Vec<Vec<u32>> = self
            .robots
            .iter()
            .map(|robot| {
                let reachable = self.distances_from(&[*robot]);
                self.shelters
                    .iter()
                    .map(|shelter| reachable.get(shelter).copied().unwrap_or(u32::MAX))
                    .collect()
            })
            .collect();

        let mut fewest = vec![u32::MAX; 1 << self.shelters.len()];
        fewest[0] = 0;

        for used in 0..fewest.len() {
            let robot = used.count_ones() as usize;
            if fewest[used] == u32::MAX || robot == self.robots.len() {
                continue;
            }
            for (shelter, distance) in distances[robot].iter().enumerate() {
                if used & (1 << shelter) == 0 {
                    let next = used | (1 << shelter);
                    fewest[next] = fewest[next].min(fewest[used].saturating_add(*distance));
                }
            }
        }

        fewest
            .iter()
            .enumerate()
            .filter(|(used, _)| used.count_ones() as usize == self.robots.len())
            .map(|(_, instructions)| *instructions)
            .min()
            .expect("Every robot can reach a shelter")
    }

    pub fn fewest_broadcasts(&self) -> u32 {
        let to_shelter = self.distances_from(&self.shelters);
        let farthest = |robots: &[Position]| {
            robots
                .iter()
                .map(|robot| to_shelter[robot])
                .max()
                .unwrap_or(0)
        };

        let start = self.robots.clone();
        let mut fewest = HashMap::from([(start.clone(), 0)]);
        let mut queue = BinaryHeap::from([Reverse((farthest(&start), 0, start))]);

        while let Some(Reverse((_, instructions, robots))) = queue.pop() {
            if fewest[&robots] < instructions {
                continue;
            }
            if farthest(&robots) == 0 {
                return instructions;
            }
            for direction in Direction::ALL {
                let moved: Vec<Position> = robots
                    .iter()
                    .map(|robot| self.step(*robot, direction))
                    .collect();
                let instructions = instructions + 1;
                if fewest.get(&moved).is_none_or(|known| instructions < *known) {
                    fewest.insert(moved.clone(), instructions);
                    queue.push(Reverse((
                        instructions + farthest(&moved),
                        instructions,
                        moved,
                    )));
                }
            }
        }

        panic!("The robots can never all be in shelters at once")
    }
}
