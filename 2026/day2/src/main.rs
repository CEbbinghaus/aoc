use itertools::Itertools;
use std::{iter, time::Instant};

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

const RANK_LUT: [usize; 256] = {
    let mut t = [0; 256];
    t[b'o' as usize] = 1;
    t[b'y' as usize] = 2;
    t[b'g' as usize] = 3;
    t[b'b' as usize] = 4;
    t[b'v' as usize] = 5;
    t
};

fn rank(v: u8) -> usize {
    RANK_LUT[v as usize]
}

fn distance(from: usize, to: usize) -> usize {
    (((to + 5) - from) % 6) + 1
}

fn solution1(waypoints: &str) -> usize {
    iter::once(0)
        .chain(waypoints.bytes().map(rank))
        .tuple_windows()
        .map(|(from, to)| distance(from, to))
        .sum()
}

fn solution2(waypoints: &str) -> usize {
    let bytes = waypoints.as_bytes();
    let smallest = [b'o', b'y', b'g', b'b', b'v']
        .iter()
        .position(|c| bytes.contains(c))
        .map_or(6, |i| i + 1);
    waypoints.len() * 6 - (6 - smallest)
}

fn main() {
    let contents = read_arg_to_string();

    let lines: Vec<_> = contents.lines().collect();

    for line in lines {
        let start = Instant::now();
        println!("Solution 1: {} in {:?}", solution1(line), start.elapsed());
        let start = Instant::now();
        println!("Solution 2: {} in {:?}", solution2(line), start.elapsed());
    }
}
