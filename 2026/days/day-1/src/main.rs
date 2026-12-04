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

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_works() {
        let resulte = part1::solution(INPUT);
        assert_eq!(resulte, 186276);
    }

    #[test]
    fn part2_works() {
        let resulte = part2::solution(INPUT);
        assert_eq!(resulte, 193050);
    }
}
