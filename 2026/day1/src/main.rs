use std::{collections::BTreeMap, time::Instant};

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn solution1(ids: &[u16]) -> u64 {
    let mut id_counts: BTreeMap<u16, u32> = BTreeMap::new();
    for id in ids.iter() {
        let value = id_counts.entry(*id).or_default();
        *value += 1;
    }

    let mut largest_id_counts: [(u64, u32); 3] = [(0, 0); 3];
    for (key, value) in id_counts.into_iter() {
        if value > largest_id_counts[0].1 {
            largest_id_counts[2] = largest_id_counts[1];
            largest_id_counts[1] = largest_id_counts[0];
            largest_id_counts[0] = (key as u64, value);
            continue;
        }
        if value > largest_id_counts[1].1 {
            largest_id_counts[2] = largest_id_counts[1];
            largest_id_counts[1] = (key as u64, value);
            continue;
        }
        if value > largest_id_counts[2].1 {
            largest_id_counts[2] = (key as u64, value);
            continue;
        }
    }
    largest_id_counts[0].0 * largest_id_counts[1].0 * largest_id_counts[2].0
}

fn solution2(ids: &[u16]) -> u64 {
    let mut id_counts: BTreeMap<u16, u32> = BTreeMap::new();
    for id in ids.iter() {
        let value = id_counts.entry(*id).or_default();
        *value += 1;
    }

    let mut smallest_id_counts: [(u64, u32); 3] = [(0, u32::MAX); 3];
    for (key, value) in id_counts.into_iter() {
        if value < smallest_id_counts[0].1 {
            smallest_id_counts[2] = smallest_id_counts[1];
            smallest_id_counts[1] = smallest_id_counts[0];
            smallest_id_counts[0] = (key as u64, value);
            continue;
        }
        if value < smallest_id_counts[1].1 {
            smallest_id_counts[2] = smallest_id_counts[1];
            smallest_id_counts[1] = (key as u64, value);
            continue;
        }
        if value < smallest_id_counts[2].1 {
            smallest_id_counts[2] = (key as u64, value);
            continue;
        }
    }
    smallest_id_counts[0].0 * smallest_id_counts[1].0 * smallest_id_counts[2].0
}

fn main() {
    let contents = read_arg_to_string();

    let lines: Vec<_> = contents
        .lines()
        .map(|v| v.parse::<u16>().unwrap())
        .collect();

    let start = Instant::now();
    println!("Solution 1: {} in {:?}", solution1(&lines), start.elapsed());
    let start = Instant::now();
    println!("Solution 2: {} in {:?}", solution2(&lines), start.elapsed());
}
