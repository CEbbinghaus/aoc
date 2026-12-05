use itertools::Itertools;
use std::time::Instant;

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn solution1(lines: &[&str]) -> usize {
    69
}

fn solution2(lines: &[&str]) -> usize {
    42
}

fn main() {
    let contents = read_arg_to_string();

    let lines: Vec<_> = contents.lines().collect();

    let start = Instant::now();
    println!("Solution 1: {} in {:?}", solution1(&lines), start.elapsed());
    let start = Instant::now();
    println!("Solution 2: {} in {:?}", solution2(&lines), start.elapsed());
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_solution1() {
        let lines: Vec<_> = "some\n\
        input\n\
        goes\n\
        here"
            .lines()
            .collect();

        assert_eq!(solution1(&lines), 69);
    }

    #[test]
    fn test_solution2() {
        let lines: Vec<_> = "some\n\
        input\n\
        goes\n\
        here"
            .lines()
            .collect();

        assert_eq!(solution2(&lines), 42);
    }

    // #[test]
    // fn test_input() {
    //     let input: Vec<_> = include_str!("../input").lines().collect();

    //     assert!(solution1(&input) < 69420)
    // }
}
