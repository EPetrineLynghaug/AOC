use colored::Colorize;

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

    const INPUT: &str = "";

    #[test]
    fn part1_works() {
        let resulte = part1::solution(INPUT);
        assert_eq!(resulte, todo!());
    }

    #[test]
    fn part2_works() {
        let resulte = part2::solution(INPUT);
        assert_eq!(resulte, todo!());
    }
}
