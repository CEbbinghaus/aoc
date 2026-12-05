// use itertools::Itertools;
use std::{
    collections::{BTreeSet, VecDeque},
    fmt::Display,
    time::Instant,
};

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

fn generate_permutations(input: &[Operation]) -> Vec<[&Operation; 3]> {
    let mut permutations = Vec::new();

    for r in 0..input.len() {
        for u in 0..input.len() {
            for v in 0..input.len() {
                permutations.push([&input[r], &input[u], &input[v]]);
            }
        }
    }

    permutations
}

#[derive(Debug, PartialEq, Eq)]
enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Substitute(usize, usize),
    Octal,
    Backspace,
}

impl From<&str> for Operation {
    fn from(value: &str) -> Self {
        let value = value.trim_matches(|v| ['[', ']'].contains(&v));
        match value {
            "oct" => Operation::Octal,
            "bksp" => Operation::Backspace,
            v if v.starts_with("*") => Operation::Multiply(v[1..].parse().unwrap()),
            v if v.starts_with("/") => Operation::Divide(v[1..].parse().unwrap()),
            v if v.contains("->") => {
                let sides: Vec<_> = v.split("->").collect();
                assert!(sides.len() == 2);
                Operation::Substitute(sides[0].parse().unwrap(), sides[1].parse().unwrap())
            }
            v => Operation::Append(v.parse().unwrap()),
        }
    }
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operation::Append(v) => write!(f, "[{v}]"),
            Operation::Multiply(v) => write!(f, "[*{v}]"),
            Operation::Divide(v) => write!(f, "[/{v}]"),
            Operation::Substitute(x, y) => write!(f, "[{x}->{y}]"),
            Operation::Octal => write!(f, "[oct]"),
            Operation::Backspace => write!(f, "[bksp]"),
        }
    }
}

impl Operation {
    fn apply(&self, mut val: usize) -> usize {
        match self {
            Operation::Multiply(v) => val * v,
            Operation::Divide(v) => val / v,
            Operation::Append(v) => {
                val *= 10;
                val += v;
                val
            }
            Operation::Backspace => {
                val /= 10;
                val
            }
            Operation::Substitute(x, y) => {
                if val == 0 {
                    if x == &0 {
                        return *y;
                    }

                    return val;
                }

                let mut exp = 1;
                while exp <= val {
                    if (val / exp) % 10 == *x {
                        val -= x * exp;
                        val += y * exp;
                    }
                    exp *= 10;
                }

                val
            }
            Operation::Octal => {
                let mut result = 0;
                let mut exp = 1;
                while val > 0 {
                    let octal = val % 8;
                    result += octal * exp;
                    exp *= 10;
                    val /= 8;
                }
                result
            }
        }
    }
}

fn solution1(operations: &[Operation]) -> usize {
    let mut answers: BTreeSet<usize> = BTreeSet::from([0]);

    let combinations = generate_permutations(operations);

    for combination in combinations {
        let mut value = 0;
        for operation in combination {
            value = operation.apply(value);
            answers.insert(value);
        }
    }

    answers.iter().sum()
}

fn solution2(operations: &[Operation]) -> usize {
    let mut answers: BTreeSet<usize> = BTreeSet::from([0]);
    let mut queue = VecDeque::new();
    queue.push_back(0);

    while let Some(value) = queue.pop_front() {
        for operation in operations {
            let next = operation.apply(value);
            if next <= 9999 && answers.insert(next) {
                queue.push_back(next);
            }
        }
    }

    answers.iter().sum()
}

fn main() {
    let contents = read_arg_to_string();

    let operations: Vec<Operation> = contents.split(' ').map(Operation::from).collect();

    let start = Instant::now();
    println!(
        "Solution 1: {} in {:?}",
        solution1(&operations),
        start.elapsed()
    );
    let start = Instant::now();
    println!(
        "Solution 2: {} in {:?}",
        solution2(&operations),
        start.elapsed()
    );
}

#[cfg(test)]
mod test {
    use super::*;

    fn apply_operations(operations: &[Operation]) -> usize {
        let mut value = 0;

        for operation in operations {
            value = operation.apply(value);
        }

        value
    }

    #[test]
    fn test_operation() {
        assert_eq!(Operation::Append(5).apply(0), 5);
        assert_eq!(
            Operation::Multiply(9).apply(Operation::Append(9).apply(0)),
            81
        );
        assert_eq!(Operation::Append(5).apply(5), 55);
        assert_eq!(Operation::Multiply(5).apply(5), 25);
        assert_eq!(Operation::Divide(7).apply(118), 16);
        assert_eq!(Operation::Divide(7).apply(16), 2);
        assert_eq!(Operation::Substitute(1, 8).apply(101), 808);
        assert_eq!(Operation::Substitute(3, 6).apply(54321), 54621);
        assert_eq!(Operation::Substitute(0, 6).apply(303030), 363636);
        assert_eq!(Operation::Substitute(0, 3).apply(30), 33);
        assert_eq!(Operation::Substitute(0, 3).apply(101), 131);
        assert_eq!(Operation::Octal.apply(123), 173);
        assert_eq!(Operation::Backspace.apply(1), 0);
        assert_eq!(Operation::Backspace.apply(9), 0);
        assert_eq!(Operation::Backspace.apply(26), 2);
        assert_eq!(Operation::Backspace.apply(2), 0);
    }

    #[test]
    fn test_solution1() {
        let input: Vec<_> = "[9] [*9] [/2] [1->9] [oct] [bksp]"
            .split(' ')
            .map(Operation::from)
            .collect();

        assert_eq!(solution1(&input), 4268);
    }

    #[test]
    fn test_solution2() {
        let input: Vec<_> = "[9] [*9] [/2] [1->9] [oct] [bksp]"
            .split(' ')
            .map(Operation::from)
            .collect();

        assert_eq!(solution2(&input), 35332647);
    }

    #[test]
    fn test_operations() {
        assert_eq!(
            apply_operations(&[Operation::Append(9), Operation::Octal, Operation::Divide(2)]),
            5
        );
    }

    #[test]
    fn test_input_solution1() {
        let input: Vec<_> = include_str!("../input")
            .trim()
            .split(' ')
            .map(Operation::from)
            .collect();

        assert!(solution1(&input) < 27202)
    }

    #[test]
    fn test_input_solution2() {
        let input: Vec<_> = include_str!("../input")
            .trim()
            .split(' ')
            .map(Operation::from)
            .collect();

        assert!(solution2(&input) > 23972)
    }
}
