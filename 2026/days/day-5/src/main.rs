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

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_works() {
        let resulte = part1::solution(INPUT);
        assert_eq!(resulte, 4268);
    }

    #[test]
    fn part2_works() {
        let resulte = part2::solution(INPUT);
        assert_eq!(resulte, 35332647);
    }
}
