use itertools::Itertools;
use std::{iter, time::Instant};

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn rank(v: u8) -> usize {
    match v {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Invalid input"),
    }
}

fn distance(from: usize, to: usize) -> usize {
    (((to + 5) - from) % 6) + 1
}

fn solution1(waypoints: &str) -> usize {
    iter::once(b'r')
        .chain(waypoints.bytes())
        .tuple_windows()
        .map(|(from, to)| distance(rank(from), rank(to)))
        .sum()
}

fn solution2(waypoints: &str) -> usize {
    let smallest = waypoints
        .bytes()
        .map(|w| distance(0, rank(w)))
        .min()
        .unwrap();
    waypoints.len() * 6 - (6 - smallest)
}

fn main() {
    let contents = read_arg_to_string();

    let lines: Vec<_> = contents.lines().collect();

    for line in lines {
        let start = Instant::now();
        println!("Solution 1: {} in {:?}", solution1(&line), start.elapsed());
        let start = Instant::now();
        println!("Solution 2: {} in {:?}", solution2(&line), start.elapsed());
    }
}
