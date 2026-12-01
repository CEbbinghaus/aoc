use std::time::Instant;

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn counts(ids: &[u16]) -> Vec<(u16, u32)> {
    let mut counts = [0u32; 1 << 16];
    for &id in ids {
        counts[id as usize] += 1;
    }

    counts
        .into_iter()
        .enumerate()
        .filter_map(|(index, count)| (count > 0).then_some((index as u16, count)))
        .collect()
}

enum Sort {
    Largest,
    Smallest,
}

fn find_first_three(v: &mut Vec<(u16, u32)>, sort: Sort) -> u32 {
    let sort_function: fn(&(u16, u32)) -> i64 = match sort {
        Sort::Smallest => |&(_, n)| n as i64,
        Sort::Largest => |&(_, n)| i64::MAX - n as i64,
    };

    v.sort_by_key(sort_function);

    v.iter().take(3).map(|&(id, _)| id as u32).product()
}

fn solution1(ids: &mut Vec<(u16, u32)>) -> u32 {
    find_first_three(ids, Sort::Largest)
}

fn solution2(ids: &mut Vec<(u16, u32)>) -> u32 {
    find_first_three(ids, Sort::Smallest)
}

fn main() {
    let contents = read_arg_to_string();

    let ids: Vec<_> = contents
        .lines()
        .map(|v| v.parse::<u16>().unwrap())
        .collect();

    let start = Instant::now();
    let mut ids = counts(&ids);
    println!("Counting records took {:?}", start.elapsed());

    let start = Instant::now();
    println!(
        "Solution 1: {} in {:?}",
        solution1(&mut ids),
        start.elapsed()
    );
    let start = Instant::now();
    println!(
        "Solution 2: {} in {:?}",
        solution2(&mut ids),
        start.elapsed()
    );
}
