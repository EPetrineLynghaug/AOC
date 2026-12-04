use colored::Colorize;

mod common;
mod part1;
mod part2;

fn main() {
    /* include_str! legger input.txt rett inn i programmet når vi kompilerer */
    let input = include_str!("../input.txt");

    /*Part one solution */
    println!(
        "{} {}",
        "Part 1:".underline(),
        format!("{}", part1::solution(input)).bold()
    );

    /*Part two solution */
    println!(
        "{} {}",
        "Part 2:".underline(),
        format!("{}", part2::solution(input)).bold()
    );
}

#[cfg(test)] /* kompileres bare når vi kjører cargo test */
mod test {
    use super::*;

    const INPUT1: &str = "#...#
.....
.....
.....
#...#";
    const INPUT2: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    const INPUT3: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    const INPUT4: &str = ".##..
.##.#
.....
#.##.
..##.";
    const INPUT5: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    const INPUT6: &str = "#####
#####
#####
#####
#####";

    #[test]
    fn part1_works() {
        assert_eq!(part1::solution(INPUT1), 1);
        assert_eq!(part1::solution(INPUT2), 1);
        assert_eq!(part1::solution(INPUT3), 2);
        assert_eq!(part1::solution(INPUT4), 2);
        assert_eq!(part1::solution(INPUT5), 5);
        assert_eq!(part1::solution(INPUT6), 30);
    }

    const INPUT7: &str = ".#...
....#
.....
#....
...#.";
    const INPUT8: &str = "..#..
.....
#...#
.....
..#..";
    const INPUT9: &str = "....#..
.......
#......
.......
......#
.......
..#....";
    const INPUT10: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    const INPUT11: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
    const INPUT12: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn part2_works() {
        assert_eq!(part2::solution(INPUT1), 1);
        assert_eq!(part2::solution(INPUT7), 1);
        assert_eq!(part2::solution(INPUT8), 1);
        assert_eq!(part2::solution(INPUT9), 1);
        assert_eq!(part2::solution(INPUT10), 6);
        assert_eq!(part2::solution(INPUT11), 6);
        assert_eq!(part2::solution(INPUT2), 5);
        assert_eq!(part2::solution(INPUT12), 196);
    }
}
