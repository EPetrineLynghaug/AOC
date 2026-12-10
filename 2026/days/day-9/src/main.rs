use colored::Colorize;

mod common;
mod part1;
mod part2;

fn main() {
    let input = include_str!("../input.txt");

    println!(
        "{} {}",
        "Part 1:".underline(),
        format!("{}", part1::solution(input)).bold()
    );

    println!(
        "{} {}",
        "Part 2:".underline(),
        format!("{}", part2::solution(input)).bold()
    );
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT1: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const INPUT2: &str = "F-7
|#|
L-J";

    const INPUT3: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn part1_works() {
        assert_eq!(part1::solution(INPUT1), 290521);
        assert_eq!(part1::solution(INPUT2), 50104);
        assert_eq!(part1::solution(INPUT3), 1853455);
    }

    #[test]
    fn part2_works() {
        assert_eq!(part2::solution(INPUT1), 662985);
        assert_eq!(part2::solution(INPUT3), 2663193);
    }
}
