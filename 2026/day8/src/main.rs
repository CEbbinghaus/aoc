use itertools::Itertools;
use std::time::Instant;

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn extract_value<'a>(val: &'a str, expected: &str) -> &'a str {
    let (key, value) = val
        .split_once(':')
        .map(|(k, v)| (k.trim(), v.trim()))
        .unwrap();

    assert!(key == expected);
    value
}

fn extract_values<'a>(lines: &[&'a str]) -> (&'a str, usize, usize) {
    let seed = extract_value(lines[0], "Seed");
    let pw_start = extract_value(lines[1], "Password start");
    let pw_len = extract_value(lines[2], "Password length");
    (
        seed,
        pw_start.parse::<usize>().unwrap() - 1,
        pw_len.parse().unwrap(),
    )
}

fn solution1(lines: &[&str]) -> String {
    let (seed, pw_start, pw_len) = extract_values(lines);
    let total_len = pw_start + pw_len;
    let mut value = String::with_capacity(pw_start + pw_len);
    value += seed;
    let mut index = 0;
    while value.len() < total_len {
        let new: String = value[index..(index + index + 1)].chars().rev().collect();
        let remaining = total_len - value.len();
        value += &new[0..new.len().min(remaining)];
        index += 1;
    }

    value[pw_start..(pw_start + pw_len)].to_string()
}

fn solution2(lines: &[&str]) -> String {
    let (seed, pw_start, pw_len) = extract_values(lines);
    let pw_start = pw_start + 100_000_000_000_000_usize;

    // yeah so this bad boy should be able to contain
    // the entire sequence of characters that will be
    // copied to the end on the very last iteration.
    // We should only need 14Mb but since we will need to
    // shift the entire sequence down to make space for more,
    // overallocating by this much should speed up the algorithm
    // by decreasing the memory copies we need to do.
    let mut monster: Vec<u8> = Vec::with_capacity(32 * 1024 * 1024);
    let mut scratchpad: Vec<u8> = Vec::with_capacity(16 * 1024 * 1024);

    monster.extend_from_slice(seed.as_bytes());

    let mut total = seed.len();
    let mut index = 0;
    // We always look one iteration ahead
    while (total + index + 1) <= pw_start {
        // once the monster has been filled, we have captured
        // all data we will be requiring for the last write
        if monster.len() < monster.capacity() {
            scratchpad.clear();
            for chunk in monster[index..(index + index + 1)].rchunks(256 * 1024) {
                scratchpad.extend(chunk.iter().rev());
            }
            let remaining = monster.capacity() - monster.len();
            monster.extend_from_slice(&scratchpad[0..scratchpad.len().min(remaining)]);
        }

        total += index + 1;
        index += 1;
    }

    // total tracks where we are up to in the string
    // subtracting pw_start gives us the distance into monster we need to travel (beyond the index);
    let offset_start = pw_start - total;

    let password = monster[index..(index + index + 1)]
        .iter()
        .rev()
        .skip(offset_start)
        .take(pw_len)
        .copied()
        .collect_vec();

    String::from_utf8(password).unwrap()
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
        let lines: Vec<_> = "Seed: abcde\n\
        Password start: 60\n\
        Password length: 8"
            .lines()
            .collect();

        assert_eq!(solution1(&lines), "dceacbed");
    }

    #[test]
    fn test_solution2() {
        let lines: Vec<_> = "Seed: abcde\n\
        Password start: 60\n\
        Password length: 8"
            .lines()
            .collect();

        assert_eq!(solution2(&lines), "edebcaac");
    }

    // #[test]
    // fn test_input() {
    //     let input: Vec<_> = include_str!("../input").lines().collect();

    //     assert!(solution1(&input) < 69420)
    // }
}
