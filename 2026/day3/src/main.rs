use itertools::Itertools;
use std::time::Instant;

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn count_squares(grid: &[&[u8]], point: (usize, usize)) -> usize {
    assert!(grid[point.1][point.0] == b'#');

    let height = grid.len();
    let width = grid[0].len();

    let horizontal_point_offsets: Vec<_> = (1..(width - point.0))
        .into_iter()
        .filter(|&x| grid[point.1][point.0 + x] == b'#')
        .collect();

    let vertical_point_offsets: Vec<_> = (1..(height - point.1))
        .into_iter()
        .filter(|&y| grid[point.1 + y][point.0] == b'#')
        .collect();

    let uniques = horizontal_point_offsets
        .into_iter()
        .filter(|v| vertical_point_offsets.contains(v))
        .collect_vec();`

    let mut total = 0;

    for v in uniques {
        if grid[point.1 + v][point.0 + v] == b'#' {
            total += 1;
        }
    }

    total
}

fn solution1(lines: &[&str]) -> usize {
    let lines: Vec<_> = lines.iter().map(|v| v.as_bytes()).collect();

    let height = lines.len();
    let width = lines[0].len();

    let mut candidates: Vec<(usize, usize)> = Vec::new();

    for x in 0..(width - 1) {
        for y in 0..(height - 1) {
            if lines[y][x] == b'#' {
                candidates.push((x, y));
            }
        }
    }

    candidates
        .into_iter()
        .map(|p| count_squares(&lines, p))
        .sum()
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

    const ONES: &[&'static str] = &[
        "#...#\n\
        .....\n\
        .....\n\
        .....\n\
        #...#",
        ".#..#\n\
        .....\n\
        .....\n\
        .#..#\n\
        .....",
        ".....\n\
        .....\n\
        .##..\n\
        .##..\n\
        .....",
        "#.###\n\
        .##.#\n\
        ##.##\n\
        .#.#.\n\
        .##.#",
    ];

    fn run_input(val: &str) -> usize {
        let lines: Vec<_> = val.lines().collect();
        solution1(&lines)
    }

    #[test]
    fn test_ones() {
        for one in ONES {
            assert_eq!(run_input(one.trim()), 1)
        }
    }

    //     #[test]
    //     fn test_input() {
    //         let input = include_str!("../input");

    //         assert!(run_input(input) < 6336)
    //     }
}
