use colored::Colorize;

mod common;
mod part1;
mod part2;

fn main() {
    let input = include_str!("../input.txt");

    println!(
        "{} {}",
        "Part 1:".underline(),
        part1::solution(input).bold()
    );

    println!(
        "{} {}",
        "Part 2:".underline(),
        part2::solution(input).bold()
    );
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_works() {
        let resulte = part1::solution(INPUT);
        assert_eq!(resulte, "dceacbed");
    }

    #[test]
    fn part2_works() {
        let resulte = part2::solution(INPUT);
        assert_eq!(resulte, "edebcaac");
    }
}
