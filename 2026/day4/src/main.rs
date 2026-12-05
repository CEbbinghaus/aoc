use std::time::Instant;

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn find_min_instructions(line: &[u8]) -> usize {
    if (0..2).contains(&line.iter().filter(|&v| *v != b'?').count()) {
        return 1;
    }

    'outer: for len in 1..=line.len() {
        let mut subsequence = line[0..len].to_vec();

        let mut sub_index = 0;
        for line_char in line {
            if *line_char != subsequence[sub_index] {
                if *line_char != b'?' && subsequence[sub_index] != b'?' {
                    // the two non '?' characters don't match
                    // the subsequence has failed
                    continue 'outer;
                }

                // It was the subsequene that had a wildcard
                // substitute it with the non-wildcard and
                // continue
                if subsequence[sub_index] == b'?' {
                    subsequence[sub_index] = *line_char;
                }
            }

            sub_index = (sub_index + 1) % subsequence.len()
        }

        return len;
    }

    line.len()
}

fn solution1(lines: &[&str]) -> usize {
    let mut total = 0;
    for line in lines {
        total += find_min_instructions(line.as_bytes());
    }
    total
}

fn solution2(lines: &[&str]) -> usize {
    let input = lines.concat();
    find_min_instructions(input.as_bytes())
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
        assert_eq!(find_min_instructions("rgbrgbrgbr".as_bytes()), 3);
        assert_eq!(find_min_instructions("rrrrrrrrrrrrrrrr".as_bytes()), 1);
        assert_eq!(find_min_instructions("???".as_bytes()), 1);
        assert_eq!(find_min_instructions("??b?????".as_bytes()), 1);
        assert_eq!(find_min_instructions("?rv".as_bytes()), 2);
        assert_eq!(find_min_instructions("o??v???y".as_bytes()), 5);
        assert_eq!(find_min_instructions("??bg?v??".as_bytes()), 4);
    }
}
