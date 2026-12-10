use std::collections::{HashMap, HashSet};

use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, newline},
    combinator::value,
    multi::{many1, separated_list1},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    fn step(self, (row, column): (usize, usize)) -> Option<(usize, usize)> {
        match self {
            Direction::Up => Some((row.checked_sub(1)?, column)),
            Direction::Down => Some((row + 1, column)),
            Direction::Left => Some((row, column.checked_sub(1)?)),
            Direction::Right => Some((row, column + 1)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trace {
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Trace {
    const ALL: [Trace; 6] = [
        Trace::Vertical,
        Trace::Horizontal,
        Trace::DownRight,
        Trace::DownLeft,
        Trace::UpRight,
        Trace::UpLeft,
    ];

    fn connects(self, direction: Direction) -> bool {
        let [first, second] = match self {
            Trace::Vertical => [Direction::Up, Direction::Down],
            Trace::Horizontal => [Direction::Left, Direction::Right],
            Trace::DownRight => [Direction::Down, Direction::Right],
            Trace::DownLeft => [Direction::Down, Direction::Left],
            Trace::UpRight => [Direction::Up, Direction::Right],
            Trace::UpLeft => [Direction::Up, Direction::Left],
        };
        direction == first || direction == second
    }

    fn print_time(self) -> u64 {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::DownRight => 5,
            Trace::DownLeft => 7,
            Trace::UpRight => 11,
            Trace::UpLeft => 13,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Tile {
    Obstruction,
    Damaged,
    Trace(Trace),
}

fn parse_tile(input: &str) -> IResult<&str, Tile> {
    alt((
        value(Tile::Obstruction, char('#')),
        value(Tile::Damaged, char('.')),
        value(Tile::Trace(Trace::Vertical), char('|')),
        value(Tile::Trace(Trace::Horizontal), char('-')),
        value(Tile::Trace(Trace::DownRight), char('F')),
        value(Tile::Trace(Trace::DownLeft), char('7')),
        value(Tile::Trace(Trace::UpRight), char('L')),
        value(Tile::Trace(Trace::UpLeft), char('J')),
    ))
    .parse(input)
}

pub fn parse_tiles(input: &str) -> IResult<&str, Vec<Vec<Tile>>> {
    separated_list1(newline, many1(parse_tile)).parse(input)
}

type Position = (usize, usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Link {
    Unknown,
    Connected,
    Cut,
}

#[derive(Debug, Clone)]
pub struct Board {
    height: usize,
    width: usize,
    open: Vec<Vec<bool>>,
    links: HashMap<(Position, Position), Link>,
}

fn link_key(first: Position, second: Position) -> (Position, Position) {
    (first.min(second), first.max(second))
}

impl From<Vec<Vec<Tile>>> for Board {
    fn from(tiles: Vec<Vec<Tile>>) -> Self {
        let height = tiles.len();
        let width = tiles.first().map_or(0, Vec::len);
        let open: Vec<Vec<bool>> = tiles
            .iter()
            .map(|row| {
                row.iter()
                    .map(|tile| !matches!(tile, Tile::Obstruction))
                    .collect()
            })
            .collect();

        let mut board = Board {
            height,
            width,
            open,
            links: HashMap::new(),
        };

        board.links = board
            .positions()
            .flat_map(|position| {
                board
                    .neighbours(position)
                    .map(move |neighbour| (link_key(position, neighbour), Link::Unknown))
            })
            .collect();

        for (row, line) in tiles.iter().enumerate() {
            for (column, tile) in line.iter().enumerate() {
                if let Tile::Trace(trace) = tile {
                    let position = (row, column);
                    for direction in Direction::ALL {
                        let link = if trace.connects(direction) {
                            Link::Connected
                        } else {
                            Link::Cut
                        };
                        match board.neighbour(position, direction) {
                            Some(neighbour) => {
                                assert!(
                                    board.set(link_key(position, neighbour), link),
                                    "The undamaged traces contradict each other"
                                );
                            }
                            None => assert_eq!(link, Link::Cut, "A trace leads off the board"),
                        }
                    }
                }
            }
        }

        board
    }
}

impl Board {
    fn positions(&self) -> impl Iterator<Item = Position> + '_ {
        (0..self.height)
            .flat_map(move |row| (0..self.width).map(move |column| (row, column)))
            .filter(|&(row, column)| self.open[row][column])
    }

    fn neighbour(&self, position: Position, direction: Direction) -> Option<Position> {
        direction
            .step(position)
            .filter(|&(row, column)| row < self.height && column < self.width)
            .filter(|&(row, column)| self.open[row][column])
    }

    fn neighbours(&self, position: Position) -> impl Iterator<Item = Position> + '_ {
        Direction::ALL
            .into_iter()
            .filter_map(move |direction| self.neighbour(position, direction))
    }

    fn links_of(&self, position: Position) -> impl Iterator<Item = (Position, Link)> + '_ {
        self.neighbours(position)
            .map(move |neighbour| (neighbour, self.links[&link_key(position, neighbour)]))
    }

    fn set(&mut self, key: (Position, Position), link: Link) -> bool {
        let current = self
            .links
            .get_mut(&key)
            .expect("Only neighbours are linked");
        match *current {
            Link::Unknown => {
                *current = link;
                true
            }
            known => known == link,
        }
    }

    fn propagate(&mut self, mut pending: Vec<Position>) -> bool {
        while let Some(position) = pending.pop() {
            let links: Vec<(Position, Link)> = self.links_of(position).collect();
            let connected = links
                .iter()
                .filter(|(_, link)| *link == Link::Connected)
                .count();
            let unknown: Vec<Position> = links
                .iter()
                .filter(|(_, link)| *link == Link::Unknown)
                .map(|(neighbour, _)| *neighbour)
                .collect();

            let decided = match (connected, connected + unknown.len()) {
                (3.., _) | (_, ..2) => return false,
                (2, _) => Link::Cut,
                (_, 2) => Link::Connected,
                _ => continue,
            };
            for neighbour in unknown {
                self.set(link_key(position, neighbour), decided);
                pending.push(neighbour);
            }
        }
        true
    }

    pub fn deduce(&mut self) -> bool {
        let everything = self.positions().collect();
        self.propagate(everything)
    }

    fn trace_at(&self, position: Position) -> Option<Trace> {
        if self
            .links_of(position)
            .any(|(_, link)| link == Link::Unknown)
        {
            return None;
        }
        let connected: Vec<Direction> = Direction::ALL
            .into_iter()
            .filter(|direction| {
                self.neighbour(position, *direction)
                    .is_some_and(|neighbour| {
                        self.links[&link_key(position, neighbour)] == Link::Connected
                    })
            })
            .collect();

        Trace::ALL
            .into_iter()
            .find(|trace| connected.iter().all(|direction| trace.connects(*direction)))
    }

    pub fn print_time(&self) -> u64 {
        self.positions()
            .filter_map(|position| self.trace_at(position).map(|trace| (position, trace)))
            .map(|((row, column), trace)| {
                trace.print_time() * (1 + row as u64 + 1000 * column as u64)
            })
            .sum()
    }

    fn circuits(&self) -> Circuits {
        let mut circuits = Circuits::default();
        for (&(first, second), link) in &self.links {
            if *link == Link::Connected {
                circuits.join(first, second);
            }
        }
        circuits
    }

    pub fn close_loop(mut self) -> Option<Board> {
        loop {
            let mut circuits = self.circuits();
            if circuits.has_loop {
                let finished = !self.links.values().any(|link| *link == Link::Unknown);
                let single = circuits.count(self.positions()) == 1;
                return (finished && single).then_some(self);
            }

            let shortcuts: Vec<(Position, Position)> = self
                .links
                .iter()
                .filter(|(_, link)| **link == Link::Unknown)
                .map(|(key, _)| *key)
                .filter(|&(first, second)| circuits.root(first) == circuits.root(second))
                .collect();
            if shortcuts.is_empty() {
                break;
            }
            for key in &shortcuts {
                self.set(*key, Link::Cut);
            }
            let touched = shortcuts
                .iter()
                .flat_map(|&(first, second)| [first, second])
                .collect();
            if !self.propagate(touched) {
                return None;
            }
        }

        let (&key, _) = self
            .links
            .iter()
            .find(|(_, link)| **link == Link::Unknown)?;
        [Link::Connected, Link::Cut].into_iter().find_map(|link| {
            let mut guess = self.clone();
            guess.set(key, link);
            guess
                .propagate(vec![key.0, key.1])
                .then(|| guess.close_loop())
                .flatten()
        })
    }
}

#[derive(Debug, Default)]
struct Circuits {
    parents: HashMap<Position, Position>,
    has_loop: bool,
}

impl Circuits {
    fn root(&mut self, position: Position) -> Position {
        let mut root = position;
        while let Some(&parent) = self.parents.get(&root).filter(|parent| **parent != root) {
            root = parent;
        }

        let mut current = position;
        while current != root {
            let next = self.parents[&current];
            self.parents.insert(current, root);
            current = next;
        }
        root
    }

    fn join(&mut self, first: Position, second: Position) {
        let (first, second) = (self.root(first), self.root(second));
        if first == second {
            self.has_loop = true;
        } else {
            self.parents.insert(first, second);
        }
    }

    fn count(&mut self, positions: impl Iterator<Item = Position>) -> usize {
        positions
            .map(|position| self.root(position))
            .collect::<HashSet<_>>()
            .len()
    }
}
