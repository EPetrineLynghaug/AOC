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

    const INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn part1_works() {
        let resulte = part1::solution(INPUT);
        assert_eq!(resulte, 16);
    }

    const INPUT2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part2_works() {
        let resulte = part2::solution(INPUT2);
        assert_eq!(resulte, 16);
    }
}
