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
        part2::solution(input).bold()
    );
}

#[cfg(test)]
mod test {
    use super::*;
    use part2::Vector;

    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_works() {
        let resulte = part1::solution(INPUT);
        assert_eq!(resulte, 6);
    }

    #[test]
    fn part2_works() {
        let anchors = [
            (1, Vector { x: 11, y: 20 }),
            (2, Vector { x: 10, y: 22 }),
            (3, Vector { x: 12, y: 20 }),
        ];
        let resulte = part2::locate(INPUT, anchors, 7);
        assert_eq!(resulte, Vector { x: 12, y: 22 });
    }
}
