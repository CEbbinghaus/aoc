use itertools::Itertools;
use std::{
    collections::BTreeMap,
    ops::{Add, Div, Mul, Neg, Sub},
    process::Output,
    time::Instant,
};

fn read_arg_to_string() -> String {
    let file = std::env::args().nth(1).expect("no file given");
    println!("Reading file: {}", file);

    let mut contents = std::fs::read_to_string(file).expect("could not read file");
    contents.truncate(contents.trim_end_matches('\n').len());
    contents
}

type InstructionMap<'a> = BTreeMap<&'a str, Instruction<'a>>;

enum Instruction<'a> {
    At(isize, isize),
    Offset(isize, isize, &'a str),
    Between(&'a str, &'a str),
}

impl<'a> Instruction<'a> {
    fn from_str_ref(value: &&'a str) -> (&'a str, Self) {
        Self::from_str(value)
    }
    fn from_str(value: &'a str) -> (&'a str, Self) {
        let parts = value.split(' ').collect_vec();
        let id = parts[0];
        assert!(parts[1] == "is");

        (
            id,
            match parts[2..] {
                ["at", pos] => {
                    let (x, y) = pos.split_once(',').unwrap();
                    let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                    Instruction::At(x, y)
                }
                [offset, "from", id] => {
                    let (dx, dy) = offset.split_once(',').unwrap();
                    let (dx, dy) = (dx.parse().unwrap(), dy.parse().unwrap());
                    Instruction::Offset(dx, dy, id)
                }
                ["between", id_a, "and", id_b] => Instruction::Between(id_a, id_b),
                _ => unreachable!("How did we get here????"),
            },
        )
    }

    fn evaluate(&self, instruction_map: &InstructionMap<'a>) -> (isize, isize) {
        match self {
            Instruction::At(x, y) => (*x, *y),
            Instruction::Offset(dx, dy, id) => {
                let base = &instruction_map[id].evaluate(instruction_map);
                (base.0 + *dx, base.1 + *dy)
            }
            Instruction::Between(id_a, id_b) => {
                let a = &instruction_map[id_a].evaluate(instruction_map);
                let b = &instruction_map[id_b].evaluate(instruction_map);
                let distance = (b.0 - a.0, b.1 - a.1);
                (a.0 + (distance.0 / 2), a.1 + (distance.1 / 2))
            }
        }
    }
}

fn parse_instruction_map<'a>(lines: &[&'a str]) -> InstructionMap<'a> {
    lines.iter().map(Instruction::from_str_ref).collect()
}

fn solution1(lines: &[&str]) -> (isize, isize) {
    let instruction_map = parse_instruction_map(lines);
    instruction_map["SHOVEL"].evaluate(&instruction_map)
}

// Oh lawd, here we go. I am learning this all as I go :/
#[derive(Clone, Copy, Debug)]
struct Fraction(isize, isize);

impl TryFrom<Fraction> for isize {
    type Error = String;
    fn try_from(value: Fraction) -> Result<Self, Self::Error> {
        if value.1 == 1 {
            return Ok(value.0);
        }

        Err(format!("{:?} cannot be represented as isize", value))
    }
}

impl Add for Fraction {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Fraction(self.0 * rhs.1 + rhs.0 * self.1, self.1 * rhs.1).simplify()
    }
}

impl Mul for Fraction {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Fraction(self.0 * rhs.0, self.1 * rhs.1).simplify()
    }
}

impl Sub for Fraction {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Fraction(self.0 * rhs.1 - rhs.0 * self.1, self.1 * rhs.1).simplify()
    }
}

impl Div for Fraction {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Fraction(self.0 * rhs.1, self.1 * rhs.0).simplify()
    }
}

impl Neg for Fraction {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Fraction(-self.0, self.1).simplify()
    }
}

impl PartialEq for Fraction {
    fn eq(&self, other: &Self) -> bool {
        let a = self.simplify();
        let b = other.simplify();
        a.0 == b.0 && a.1 == b.1
    }
}

impl Fraction {
    fn simplify(self) -> Self {
        let gcd = Self::gcd(self.0, self.1);
        Self(self.0 / gcd, self.1 / gcd)
    }

    fn gcd(mut a: isize, mut b: isize) -> isize {
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        a
    }

    fn lcd(a: isize, b: isize) -> isize {
        if a == 0 || b == 0 {
            return 0;
        }
        (a / Self::gcd(a, b)) * b
    }
}
#[derive(Clone, Copy, Debug)]
struct Term<'a>(&'a str, Fraction);
#[derive(Clone, Debug)]
struct Equation<'a>(Vec<Term<'a>>, Fraction);

fn parse_sparse_vectors<'a>(lines: &[&'a str]) -> (Vec<Equation<'a>>, Vec<Equation<'a>>) {
    let mut sparse_x = Vec::new();
    let mut sparse_y = Vec::new();

    for line in lines {
        let parts = line.split(' ').collect_vec();
        let id = parts[0];
        assert!(parts[1] == "is");

        match parts[2..] {
            ["at", pos] => {
                let (x, y) = pos.split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());

                // X = 5
                // 1X = 5
                sparse_x.push(Equation(vec![Term(id, Fraction(1, 1))], Fraction(x, 1)));
                sparse_y.push(Equation(vec![Term(id, Fraction(1, 1))], Fraction(y, 1)));
            }
            [offset, "from", id_a] => {
                let (dx, dy) = offset.split_once(',').unwrap();
                let (dx, dy) = (dx.parse().unwrap(), dy.parse().unwrap());

                // X = A + 5
                // X - A = 5
                // 1X + -1A = 5
                sparse_x.push(Equation(
                    vec![Term(id, Fraction(1, 1)), Term(id_a, Fraction(-1, 1))],
                    Fraction(dx, 1),
                ));
                sparse_y.push(Equation(
                    vec![Term(id, Fraction(1, 1)), Term(id_a, Fraction(-1, 1))],
                    Fraction(dy, 1),
                ));
            }
            ["between", id_a, "and", id_b] => {
                // X = (A + B) / 2
                // 2X = (A + B)
                // 2X - (A + B) = 0
                // 2X + -1A + -1B = 0
                let equation = Equation(
                    vec![
                        Term(id, Fraction(2, 1)),
                        Term(id_a, Fraction(-1, 1)),
                        Term(id_b, Fraction(-1, 1)),
                    ],
                    Fraction(0, 1),
                );
                sparse_x.push(equation.clone());
                sparse_y.push(equation);
            }
            _ => unreachable!("How did we get here????"),
        }
    }

    (sparse_x, sparse_y)
}

fn reduce_sparse_vec<'a>(sparse: &mut Vec<Equation<'a>>) {
    let len = sparse.len();

    {
        for equation in sparse.iter() {
            println!("{:?}", equation);
        }
    }

    for i in 0..len {
        if sparse[i].0.is_empty() {
            continue;
        }

        // First we scale all terms based on our pivot
        let term = {
            let equation = &mut sparse[i];

            // coefficient of term_x
            let c = equation.0[0].1;
            for term in &mut equation.0 {
                term.1 = term.1 / c;
            }
            equation.1 = equation.1 / c;

            equation.0[0]
        };

        // clone the scaled terms for use in eliminating other rows
        let terms: BTreeMap<_, _> = sparse[i].0.iter().map(|v| (v.0, v.1)).collect();
        let constant = sparse[i].1;

        println!("Running against {:?} with terms {:?}", term, terms);

        for j in i + 1..len {
            // we cannot simplify this equation
            let Some(position) = sparse[j].0.iter().position(|t| t.0 == term.0) else {
                continue;
            };

            let equation = &mut sparse[j];

            // Calculate the inverse coefficient of our search term in j
            let c = -equation.0[position].1;

            equation.1 = equation.1 + c * constant;

            for i_term in equation.0.iter_mut().filter(|t| terms.contains_key(t.0)) {
                i_term.1 = i_term.1 + (c * terms[i_term.0]);
            }

            let missing_terms = terms
                .iter()
                .filter(|(t, _)| !equation.0.iter().any(|v| &v.0 == *t))
                .collect_vec();

            for (variable, fraction) in missing_terms {
                equation.0.push(Term(*variable, c * *fraction));
            }

            equation.0 = equation
                .0
                .iter()
                .filter(|term| term.1 != Fraction(0, 1))
                .copied()
                .collect();

            println!(
                "Row {} after substitution of variable {} has terms {:?}",
                j, term.0, equation.0
            );
        }
    }

    for i in (0..len).rev() {
        if sparse[i].0.is_empty() {
            continue;
        }

        // First we scale all terms based on our pivot
        let term = {
            let equation = &mut sparse[i];

            assert!(
                equation.0.len() > 0,
                "Equation {:?} no longer has a term",
                equation
            );

            // coefficient of term_x
            let c = equation.0[0].1;
            for term in &mut equation.0 {
                term.1 = term.1 / c;
            }
            equation.1 = equation.1 / c;

            equation.0[0]
        };

        // clone the scaled terms for use in eliminating other rows
        let terms: BTreeMap<_, _> = sparse[i].0.iter().map(|v| (v.0, v.1)).collect();
        let constant = sparse[i].1;

        for j in 0..i {
            // we cannot simplify this equation
            let Some(position) = sparse[j].0.iter().position(|t| t.0 == term.0) else {
                continue;
            };

            let equation = &mut sparse[j];

            // Calculate the inverse coefficient of our search term in j
            let c = -equation.0[position].1;

            equation.1 = equation.1 + c * constant;

            for term in equation.0.iter_mut().filter(|t| terms.contains_key(t.0)) {
                term.1 = term.1 + (c * terms[term.0]);
            }

            let missing_terms = terms
                .iter()
                .filter(|(t, _)| !equation.0.iter().any(|v| &v.0 == *t))
                .collect_vec();

            for (variable, fraction) in missing_terms {
                equation.0.push(Term(*variable, c * *fraction));
            }

            equation.0 = equation
                .0
                .iter()
                .filter(|term| term.1 != Fraction(0, 1))
                .copied()
                .collect();
        }
    }
}

fn solution2(lines: &[&str]) -> (isize, isize) {
    let (mut sparse_x, mut sparse_y) = parse_sparse_vectors(lines);
    assert_eq!(sparse_x.len(), sparse_y.len());

    reduce_sparse_vec(&mut sparse_x);
    reduce_sparse_vec(&mut sparse_y);

    let result_x: isize = sparse_x
        .iter()
        .find_map(|eq| {
            eq.0.iter()
                .find(|t| t.0 == "X")
                .and_then(|_| Some(eq.1.try_into().ok()?))
        })
        .expect("X x component to be evaluated");

    let result_y: isize = sparse_y
        .iter()
        .find_map(|eq| {
            eq.0.iter()
                .find(|t| t.0 == "X")
                .and_then(|_| Some(eq.1.try_into().ok()?))
        })
        .expect("X y component to be evaluated");

    (result_x, result_y)
}

fn main() {
    let contents = read_arg_to_string();

    let lines: Vec<_> = contents.lines().collect();

    let start = Instant::now();
    println!(
        "Solution 1: {:?} in {:?}",
        solution1(&lines),
        start.elapsed()
    );
    let start = Instant::now();
    println!(
        "Solution 2: {:?} in {:?}",
        solution2(&lines),
        start.elapsed()
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_operations() {
        let instruction_map = parse_instruction_map(&[
            "A is at 10606,13707",
            "B is +246,-1612 from A",
            "C is between A and B",
        ]);
        assert_eq!(
            instruction_map["A"].evaluate(&instruction_map),
            (10606, 13707)
        );
        assert_eq!(
            instruction_map["B"].evaluate(&instruction_map),
            (10852, 12095)
        );
        assert_eq!(
            instruction_map["C"].evaluate(&instruction_map),
            (10729, 12901)
        );
    }

    #[test]
    fn test_solution1() {
        assert_eq!(
            solution1(&[
                "A is at 10606,13707",
                "B is +17,-161 from A",
                "C is -91,+60 from D",
                "E is at 10379,13888",
                "G is +0,-0 from H",
                "SHOVEL is between F and C",
                "F is at 9960,13817",
                "D is between E and B",
            ]),
            (10185, 13797)
        );
    }

    #[test]
    fn test_add() {
        assert_eq!(Fraction(1, 2) + Fraction(1, 2), Fraction(1, 1));
        assert_eq!(Fraction(1, 3) + Fraction(1, 6), Fraction(1, 2));
        assert_eq!(Fraction(1, 2) + Fraction(-1, 2), Fraction(0, 1));
        assert_eq!(Fraction(2, 3) + Fraction(3, 4), Fraction(17, 12));
    }

    #[test]
    fn test_sub() {
        assert_eq!(Fraction(3, 4) - Fraction(1, 4), Fraction(1, 2));
        assert_eq!(Fraction(1, 3) - Fraction(1, 2), Fraction(-1, 6));
    }

    #[test]
    fn test_mul() {
        assert_eq!(Fraction(2, 3) * Fraction(3, 4), Fraction(1, 2));
        assert_eq!(Fraction(-1, 3) * Fraction(3, 1), Fraction(-1, 1));
        assert_eq!(Fraction(5, 6) * Fraction(0, 1), Fraction(0, 1));
    }

    #[test]
    fn test_div() {
        assert_eq!(Fraction(1, 2) / Fraction(1, 4), Fraction(2, 1));
        assert_eq!(Fraction(2, 3) / Fraction(4, 3), Fraction(1, 2));
        assert_eq!(Fraction(-3, 4) / Fraction(3, 8), Fraction(-2, 1));
    }

    #[test]
    fn test_reduce() {
        assert_eq!(Fraction(4, 6), Fraction(2, 3));
        assert_eq!(Fraction(6, 4), Fraction(3, 2));
        assert_eq!(Fraction(-4, 6), Fraction(-2, 3));
        assert_eq!(Fraction(4, -6), Fraction(-2, 3));
        assert_eq!(Fraction(-4, -6), Fraction(2, 3));
        assert_eq!(Fraction(1, -2), Fraction(-1, 2));
        assert_eq!(Fraction(0, 1), Fraction(0, 1));
        assert_eq!(Fraction(0, 200), Fraction(0, 1));
        assert_eq!(Fraction(0, -225), Fraction(0, 1));
    }

    #[test]
    fn test_neg() {
        assert_eq!(-Fraction(1, 2), Fraction(-1, 2));
        assert_eq!(-Fraction(-1, 2), Fraction(1, 2));
        assert_eq!(-Fraction(0, 1), Fraction(0, 1));
    }

    #[test]
    fn test_solution2() {
        let lines = &["A is at 6,0", "B is between A and C", "C is 2,0 from B"];
        let (mut sparse_x, _) = parse_sparse_vectors(lines);

        reduce_sparse_vec(&mut sparse_x);

        println!("Resolved Terms {:?}", sparse_x);
        assert!(sparse_x.iter().all(|v| v.0.len() == 1));

        let result: BTreeMap<&str, isize> = sparse_x
            .iter()
            .map(|v| (v.0[0].0, v.1.try_into().expect("Number to be whole")))
            .collect();

        assert_eq!(result["A"], 6);
        assert_eq!(result["B"], 8);
        assert_eq!(result["C"], 10);
    }

    // #[test]
    // fn test_input() {
    //     let input: Vec<_> = include_str!("../input").lines().collect();

    //     assert!(solution1(&input) < 69420)
    // }
}
