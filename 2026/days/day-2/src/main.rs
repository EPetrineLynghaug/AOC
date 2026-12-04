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

    const INPUT1: &str = "obbvb";
    const INPUT2: &str = "roygbv";
    const INPUT3: &str = "vbgyor";
    const INPUT4: &str = "vvvvvv";
    const INPUT5: &str = "rybryb";
    const INPUT6: &str = "vrvbvg";
    const INPUT7: &str = "groovyyoyo";
    const INPUT8: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_works() {
        assert_eq!(part1::solution(INPUT1), 16);
        assert_eq!(part1::solution(INPUT2), 11);
        assert_eq!(part1::solution(INPUT3), 30);
        assert_eq!(part1::solution(INPUT4), 35);
    }

    #[test]
    fn part2_works() {
        assert_eq!(part2::solution(INPUT5), 32);
        assert_eq!(part2::solution(INPUT6), 33);
        assert_eq!(part2::solution(INPUT7), 55);
        assert_eq!(part2::solution(INPUT8), 103);
    }
}
