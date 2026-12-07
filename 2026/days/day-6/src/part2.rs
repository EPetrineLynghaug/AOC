use std::ops::{Add, Mul, Sub};

use crate::common::{Grid, Wiring, parse_lights};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vector {
    pub x: i64,
    pub y: i64,
}

impl Add for Vector {
    type Output = Vector;

    fn add(self, other: Vector) -> Vector {
        Vector {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Vector {
    type Output = Vector;

    fn sub(self, other: Vector) -> Vector {
        Vector {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Mul<i64> for Vector {
    type Output = Vector;

    fn mul(self, factor: i64) -> Vector {
        Vector {
            x: self.x * factor,
            y: self.y * factor,
        }
    }
}

impl From<(i64, i64)> for Vector {
    fn from((x, y): (i64, i64)) -> Self {
        Vector { x, y }
    }
}

/* En 2x2-matrise skrevet som to kolonner. Å snu, rotere og strekke rutenettet
er det samme som å gange med en slik matrise */
#[derive(Debug, Clone, Copy)]
struct Matrix {
    first: Vector,
    second: Vector,
}

impl Matrix {
    fn determinant(&self) -> i64 {
        self.first.x * self.second.y - self.second.x * self.first.y
    }

    fn apply(&self, vector: Vector) -> Vector {
        self.first * vector.x + self.second * vector.y
    }

    /* Matrisen M som sender `from` til `to`, altså M = to * from⁻¹.
    from⁻¹ er (1 / det) ganger den adjungerte, så vi deler på det helt til slutt */
    fn mapping(from: Matrix, to: Matrix) -> Matrix {
        let det = from.determinant();
        let divide = |vector: Vector| {
            assert!(
                vector.x % det == 0 && vector.y % det == 0,
                "The grid should land on whole coordinates"
            );
            Vector {
                x: vector.x / det,
                y: vector.y / det,
            }
        };

        Matrix {
            first: divide(to.first * from.second.y - to.second * from.first.y),
            second: divide(to.second * from.first.x - to.first * from.second.x),
        }
    }
}

/* Lampe 1, 2 og 3 sine faste plasser. Testen bruker andre plasser, derfor er de et argument */
const ANCHORS: [(u32, Vector); 3] = [
    (1, Vector { x: 47, y: 30 }),
    (2, Vector { x: 29, y: 59 }),
    (3, Vector { x: 56, y: 35 }),
];

pub fn solution(input: &str) -> String {
    let lamp = locate(input, ANCHORS, 2026);
    format!("{},{}", lamp.x, lamp.y)
}

/* Vi finner matrisen ut fra hvordan lampe 2 og 3 ligger i forhold til lampe 1,
og bruker den samme matrisen på lampa vi leter etter */
pub fn locate(input: &str, anchors: [(u32, Vector); 3], target: u32) -> Vector {
    let lights = parse_lights(input).expect("Couldn't parse the lights").1;
    let grid = Grid::build(&Wiring::from(lights.as_slice()));
    let position = |id: u32| Vector::from(grid.position(id));

    let [
        (origin, world),
        (second, second_world),
        (third, third_world),
    ] = anchors;

    let in_grid = Matrix {
        first: position(second) - position(origin),
        second: position(third) - position(origin),
    };
    let in_world = Matrix {
        first: second_world - world,
        second: third_world - world,
    };

    let transform = Matrix::mapping(in_grid, in_world);
    world + transform.apply(position(target) - position(origin))
}
