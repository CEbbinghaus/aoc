use itertools::Itertools;
use std::{collections::BTreeMap, time::Instant};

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

fn solution2<'a>(lines: &[&'a str]) -> (isize, isize) {
    use z3::{SatResult, Solver, ast::Real};

    // One pair of real-valued unknowns per location id. Reals keep midpoints exact.
    let mut vars: BTreeMap<&'a str, (Real, Real)> = BTreeMap::new();
    let mut var = |id: &'a str| {
        vars.entry(id)
            .or_insert_with(|| {
                (
                    Real::new_const(format!("{id}_x")),
                    Real::new_const(format!("{id}_y")),
                )
            })
            .clone()
    };
    let num = |n: isize| Real::from_rational(n as i64, 1);

    let solver = Solver::new();
    for line in lines {
        let (id, instruction) = Instruction::from_str(line);
        let (x, y) = var(id);
        match instruction {
            Instruction::At(px, py) => {
                solver.assert(x.eq(num(px)));
                solver.assert(y.eq(num(py)));
            }
            Instruction::Offset(dx, dy, from) => {
                let (fx, fy) = var(from);
                solver.assert(x.eq(fx + num(dx)));
                solver.assert(y.eq(fy + num(dy)));
            }
            Instruction::Between(a, b) => {
                let (ax, ay) = var(a);
                let (bx, by) = var(b);
                solver.assert((num(2) * x).eq(ax + bx));
                solver.assert((num(2) * y).eq(ay + by));
            }
        }
    }

    assert_eq!(
        solver.check(),
        SatResult::Sat,
        "instructions are contradictory"
    );
    let model = solver
        .get_model()
        .expect("a model for a satisfiable system");

    let (x, y) = var("X");
    let value = |v: &Real| {
        let (n, d) = model
            .eval(v, true)
            .and_then(|r| r.as_rational())
            .expect("X to have a rational value");
        assert_eq!(d, 1, "X is not on whole coordinates: {n}/{d}");
        n as isize
    };
    let (rx, ry) = (value(&x), value(&y));

    // Z3 returns *a* model; make sure no other position for X also fits.
    solver.assert(x.ne(num(rx)) | y.ne(num(ry)));
    assert_eq!(
        solver.check(),
        SatResult::Unsat,
        "X is not uniquely determined"
    );

    (rx, ry)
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
    fn test_solution2() {
        assert_eq!(
            solution2(&["A is at 6,0", "X is between A and C", "C is +2,+0 from X"]),
            (8, 0)
        );
    }

    // #[test]
    // fn test_input() {
    //     let input: Vec<_> = include_str!("../input").lines().collect();

    //     assert!(solution1(&input) < 69420)
    // }
}
