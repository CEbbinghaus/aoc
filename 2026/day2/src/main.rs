use itertools::Itertools;
use std::{iter, time::Instant};

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn parse_line_to_waypoints(line: &str) -> Vec<Waypoint> {
    // iter::once(Waypoint::Red)
    //     .chain(line.chars().map(|c| c.into()))
    //     .collect()
    line.chars().map(|c| c.into()).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("Invalid waypoint input"),
        }
    }
}

impl From<usize> for Waypoint {
    fn from(value: usize) -> Self {
        match value {
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            5 => Self::Violet,
            _ => panic!("Invalid waypoint input"),
        }
    }
}

const WAYPOINTS: [Waypoint; 6] = [
    Waypoint::Red,
    Waypoint::Orange,
    Waypoint::Yellow,
    Waypoint::Green,
    Waypoint::Blue,
    Waypoint::Violet,
];

const WAYPOINT_DISTANCES: [[usize; 6]; 6] = generate_distances();
const BEST_NEXT: [[Waypoint; 5]; 6] = generate_next_map();

const fn generate_next_map() -> [[Waypoint; 5]; 6] {
    let mut map = [[Waypoint::Red; 5]; 6];

    let mut i = 0;
    while i < WAYPOINTS.len() {
        let mut j = 0;
        while j < WAYPOINTS.len() {
            if i == j {
                j += 1;
                continue;
            }
            map[i][5 - WAYPOINT_DISTANCES[i][j]] = WAYPOINTS[j];
            j += 1;
        }
        i += 1;
    }

    map
}

const fn generate_distances() -> [[usize; 6]; 6] {
    let mut map = [[0; 6]; 6];

    let mut i = 0;
    while i < WAYPOINTS.len() {
        let mut j = 0;
        while j < WAYPOINTS.len() {
            let distance = (((j + 5) - i) % 6) + 1;
            map[i][j] = distance;
            j += 1;
        }
        i += 1;
    }

    map
}

fn solution1(waypoints: &[Waypoint]) -> usize {
    iter::once(&Waypoint::Red)
        .chain(waypoints.iter())
        .tuple_windows()
        .map(|(from, to)| WAYPOINT_DISTANCES[*from as usize][*to as usize])
        .sum()
}

fn solution2(waypoints: &[Waypoint]) -> usize {
    let mut waypoint_counts = [0; 6];
    waypoint_counts[0] += 1;

    for waypoint in waypoints {
        waypoint_counts[*waypoint as usize] += 1;
    }

    let mut waypoint_colours: Vec<Waypoint> = (0..6)
        .into_iter()
        .filter_map(|v| (waypoint_counts[v] > 0).then_some(v.into()))
        .collect();

    let mut total = 0;
    let mut current = waypoint_colours.remove(0);

    total += (waypoint_counts[current as usize] - 1) * 6;

    while !waypoint_colours.is_empty() {
        let next = *BEST_NEXT[current as usize]
            .iter()
            .find(|x| waypoint_colours.contains(x))
            .expect("To find a value");
        waypoint_colours.remove(waypoint_colours.iter().position(|v| *v == next).unwrap());
        total += WAYPOINT_DISTANCES[current as usize][next as usize];
        total += (waypoint_counts[next as usize] - 1) * 6;
        current = next;
    }

    total
}

fn main() {
    let contents = read_arg_to_string();

    let lines: Vec<_> = contents.lines().collect();

    for line in lines {
        let waypoints = parse_line_to_waypoints(line);

        let start = Instant::now();
        println!(
            "Solution 1: {} in {:?}",
            solution1(&waypoints),
            start.elapsed()
        );
        let start = Instant::now();
        println!(
            "Solution 2: {} in {:?}",
            solution2(&waypoints),
            start.elapsed()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        assert_eq!(WAYPOINT_DISTANCES[5][0], 1);
        assert_eq!(WAYPOINT_DISTANCES[2][5], 3);
        assert_eq!(WAYPOINT_DISTANCES[5][2], 3);
        assert_eq!(WAYPOINT_DISTANCES[0][0], 6);
        assert_eq!(WAYPOINT_DISTANCES[1][1], 6);
        assert_eq!(WAYPOINT_DISTANCES[2][2], 6);
        assert_eq!(WAYPOINT_DISTANCES[3][3], 6);
        assert_eq!(WAYPOINT_DISTANCES[4][4], 6);
        assert_eq!(WAYPOINT_DISTANCES[5][5], 6);
        assert_eq!(WAYPOINT_DISTANCES[0][1], 1);
        assert_eq!(WAYPOINT_DISTANCES[0][2], 2);
        assert_eq!(WAYPOINT_DISTANCES[0][3], 3);
        assert_eq!(WAYPOINT_DISTANCES[0][4], 4);
        assert_eq!(WAYPOINT_DISTANCES[0][5], 5);
        assert!(WAYPOINT_DISTANCES[5][4] > WAYPOINT_DISTANCES[5][3]);
    }
}
