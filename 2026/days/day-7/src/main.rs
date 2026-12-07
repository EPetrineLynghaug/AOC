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
        part1::solution(input).bold()
    );

    /*Part two solution */
    println!(
        "{} {}",
        "Part 2:".underline(),
        part2::solution(input).bold()
    );
}

#[cfg(test)] /* kompileres bare når vi kjører cargo test */
mod test {
    use super::*;

    const INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_works() {
        let resulte = part1::solution(INPUT);
        assert_eq!(resulte, "10185,13797");
    }

    /* Eget eksempel: B og C peker på hverandre, så de kan bare løses sammen */
    const INPUT2: &str = "A is at 0,0
X is +1,+1 from C
B is between A and C
C is +4,+2 from B";

    #[test]
    fn part2_works() {
        let resulte = part2::solution(INPUT2);
        assert_eq!(resulte, "9,5");
    }
}
