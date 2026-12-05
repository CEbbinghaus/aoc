use itertools::{Itertools, iproduct};
use std::time::Instant;

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn find_square_candidates(grid: &[&[u8]]) -> Vec<(usize, usize)> {
    let height = grid.len();
    let width = grid[0].len();

    let mut candidates: Vec<(usize, usize)> = Vec::new();

    for y in 0..(height - 1) {
        for x in 0..(width - 1) {
            if grid[y][x] == b'#' {
                candidates.push((x, y));
            }
        }
    }

    candidates
}

fn count_grid_squares(grid: &[&[u8]], point: (usize, usize)) -> usize {
    let size = grid.len();
    let max_point = point.0.max(point.1);

    (1..(size - max_point))
        .into_iter()
        .filter(|&v| {
            grid[point.1][point.0 + v] == b'#'
                && grid[point.1 + v][point.0] == b'#'
                && grid[point.1 + v][point.0 + v] == b'#'
        })
        .count()
}

fn count_angled_squares(grid: &[&[u8]], point: (usize, usize)) -> usize {
    let height = grid.len();
    let width = grid[0].len();

    let mut total = 0;

    // x  y
    // +dx +dy - p1
    // -dy +dx - p2
    // -dx -dy - p3
    // +dy -dx - p0
    for (dx, dy) in iproduct!(1..(width - point.0), 1..(height - point.1)) {
        let (dx, dy) = (dx as isize, dy as isize);
        let mut p = (point.0 as isize + dx, point.1 as isize + dy);

        let test_point = |p: (isize, isize)| -> bool {
            let result = p.0 < 0
                || p.0 >= width as isize
                || p.1 < 0
                || p.1 >= height as isize
                || grid[p.1 as usize][p.0 as usize] != b'#';

            result
        };

        // No trees?
        if test_point(p) {
            continue;
        }

        p = (p.0 - dy, p.1 + dx);
        if test_point(p) {
            continue;
        }

        p = (p.0 - dx, p.1 - dy);
        if test_point(p) {
            continue;
        }

        p = (p.0 + dy, p.1 - dx);
        assert!(p.0 as usize == point.0 && p.1 as usize == point.1);

        total += 1;
    }

    total
}

fn solution1(grid: &[&[u8]]) -> usize {
    assert!(grid.len() == grid[0].len());

    let candidates = find_square_candidates(grid);

    candidates
        .into_iter()
        .map(|point| count_grid_squares(grid, point))
        .sum()
}

fn solution2(grid: &[&[u8]]) -> usize {
    assert!(grid.len() == grid[0].len());

    let candidates = find_square_candidates(grid);

    candidates
        .into_iter()
        .map(|point| count_grid_squares(grid, point) + count_angled_squares(grid, point))
        .sum()
}

fn main() {
    let contents = read_arg_to_string();

    let lines: Vec<_> = contents.lines().map(|v| v.as_bytes()).collect();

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

    fn run_input_solution1(val: &str) -> usize {
        let lines: Vec<_> = val.lines().map(|v| v.as_bytes()).collect();
        solution1(&lines)
    }

    #[test]
    fn test_ones_solution1() {
        for one in ONES {
            assert_eq!(run_input_solution1(one.trim()), 1);
        }
    }

    const TWOES: &[&'static str] = &[
        "#..#\n\
        .##.\n\
        .##.\n\
        #..#",
        "#...#\n\
        .....\n\
        ..#.#\n\
        .....\n\
        #.#.#",
        "#...#..\n\
        .......\n\
        ..#...#\n\
        .......\n\
        #...#..\n\
        .......\n\
        ..#...#",
        ".##..\n\
        .##.#\n\
        .....\n\
        #.##.\n\
        ..##.",
    ];

    #[test]
    fn test_twoes() {
        for two in TWOES {
            assert_eq!(run_input_solution1(two.trim()), 2);
        }
    }

    #[test]
    fn test_more() {
        assert_eq!(
            run_input_solution1(
                "#.#.#\n\
                 .....\n\
                 #.#.#\n\
                 .....\n\
                 #.#.#"
                    .trim()
            ),
            5
        );
        assert_eq!(
            run_input_solution1(
                "
                #####\n\
                #####\n\
                #####\n\
                #####\n\
                #####"
                    .trim()
            ),
            30
        )
    }

    const ROTATED_ONES: &[&'static str] = &[
        "
        #...#\n\
        .....\n\
        .....\n\
        .....\n\
        #...#",
        "
        .#...\n\
        ....#\n\
        .....\n\
        #....\n\
        ...#.",
        "
        ..#..\n\
        .....\n\
        #...#\n\
        .....\n\
        ..#..",
        "
        ....#..\n\
        .......\n\
        #......\n\
        .......\n\
        ......#\n\
        .......\n\
        ..#....",
    ];

    fn run_input_solution2(val: &str) -> usize {
        let lines: Vec<_> = val.lines().map(|v| v.as_bytes()).collect();
        solution2(&lines)
    }

    #[test]
    fn test_ones_solution2() {
        for one in ROTATED_ONES {
            assert_eq!(
                run_input_solution2(one.trim()),
                1,
                "\nInput:\n{}",
                one.trim()
            );
        }
    }

    //     #[test]
    //     fn test_input() {
    //         let input = include_str!("../input");

    //         assert!(run_input(input) < 6336)
    //     }
}
