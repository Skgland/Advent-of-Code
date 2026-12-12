use std::{collections::BTreeSet, fmt::Debug, ops::RangeInclusive};

use helper::{TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day11.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day11.example1.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "11", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "11", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

struct Inst {
    op: Op,
    cond: Option<Cond>,
}

impl Debug for Inst {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.op {
            Op::Add { summand } => {
                write!(f, "acc = acc + {summand}")?;
            }
            Op::Sub { minuend } => {
                write!(f, "acc = {minuend} - acc")?;
            }
        }

        if let Some(cond) = &self.cond {
            match cond {
                Cond::Lt(val) => {
                    write!(f, " if acc < {val}")?;
                }
                Cond::Gt(val) => {
                    write!(f, " if acc > {val}")?;
                }
            }
        }

        Ok(())
    }
}

impl Inst {
    fn run(&self, acc: &mut i64) {
        if self.cond.as_ref().is_none_or(|cond| cond.eval(*acc)) {
            *acc = self.op.eval(*acc);
        }
    }
}

enum Op {
    Add { summand: i64 },
    Sub { minuend: i64 },
}

impl Op {
    fn eval(&self, acc: i64) -> i64 {
        match self {
            Op::Add { summand } => acc + summand,
            Op::Sub { minuend } => minuend - acc,
        }
    }

    fn inverse_eval(&self, acc: i64) -> i64 {
        match self {
            // acc = summand + new_acc
            // acc - summand = new_acc
            Op::Add { summand } => acc - summand,
            // acc = minuend - new_acc
            // acc + new_acc = minuend
            // new_acc = minuend - acc
            Op::Sub { minuend } => minuend - acc,
        }
    }

    fn inverse_eval_range(&self, range: RangeInclusive<i64>) -> RangeInclusive<i64> {
        let mut bounds = [
            self.inverse_eval(*range.start()),
            self.inverse_eval(*range.end()),
        ];
        bounds.sort();
        let [min, max] = bounds;
        min..=max
    }
}

enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn eval(&self, acc: i64) -> bool {
        match *self {
            Cond::Lt(val) => acc < val,
            Cond::Gt(val) => acc > val,
        }
    }
}

fn parse_op(input: &str) -> Op {
    if let Some(val) = input.strip_prefix("acc = acc + ") {
        Op::Add {
            summand: val.parse().unwrap(),
        }
    } else if let Some(val) = input.strip_circumfix("acc = ", " - acc") {
        Op::Sub {
            minuend: val.parse().unwrap(),
        }
    } else {
        unreachable!()
    }
}

fn parse_cond(input: &str) -> Cond {
    if let Some(val) = input.strip_prefix("acc < ") {
        Cond::Lt(val.parse().unwrap())
    } else if let Some(val) = input.strip_prefix("acc > ") {
        Cond::Gt(val.parse().unwrap())
    } else {
        unreachable!()
    }
}

fn parse_input(input: &str) -> impl Iterator<Item = Inst> + '_ {
    input.lines().map(|line| {
        if let Some((op, cond)) = line.split_once(" if ") {
            Inst {
                op: parse_op(op),
                cond: Some(parse_cond(cond)),
            }
        } else {
            Inst {
                op: parse_op(line),
                cond: None,
            }
        }
    })
}

fn calc_location(insts: &[Inst], item_id: i64) -> i64 {
    let mut acc = item_id;

    for inst in insts {
        inst.run(&mut acc);
    }

    acc
}

struct LocationIter<'insts> {
    insts: &'insts [Inst],
    todo: Vec<(usize, i64)>,
}

impl Iterator for LocationIter<'_> {
    type Item = i64;

    fn next(&mut self) -> Option<Self::Item> {
        'outer: loop {
            let (mut idx, mut acc) = self.todo.pop()?;

            while idx > 0 {
                idx -= 1;
                let inst = &self.insts[idx];
                let new_acc = inst.op.inverse_eval(acc);

                if let Some(cond) = &inst.cond {
                    match (!cond.eval(acc), cond.eval(new_acc)) {
                        (true, true) => self.todo.push((idx, new_acc)),
                        (true, false) => {
                            // noop
                        }
                        (false, true) => acc = new_acc,
                        (false, false) => {
                            continue 'outer;
                        }
                    }
                } else {
                    acc = new_acc;
                }
            }

            break Some(acc);
        }
    }
}

fn calc_locations_backwards(insts: &[Inst], item_id: i64) -> usize {
    #[expect(
        clippy::single_range_in_vec_init,
        reason = "we indeed want a vec containing a single range"
    )]
    let mut acc_ranges = vec![item_id..=item_id];
    let mut next_acc_ranges = vec![];

    for inst in insts.iter().rev() {
        dbg!(&acc_ranges, inst);

        for range in acc_ranges.drain(..) {
            let op_range = inst.op.inverse_eval_range(range.clone());

            if let Some(cond) = &inst.cond {
                let (op_range, nop_range) = match *cond {
                    Cond::Lt(val) => {
                        let op = (*op_range.start())..=(*op_range.end()).min(val - 1);
                        let nop = (*range.start()).max(val)..=*range.end();
                        (op, nop)
                    }
                    Cond::Gt(val) => {
                        let op = (*op_range.start()).max(val + 1)..=(*op_range.end());
                        let nop = (*range.start())..=(*range.end()).min(val);
                        (op, nop)
                    }
                };

                if !op_range.is_empty() {
                    next_acc_ranges.push(op_range);
                }

                if !nop_range.is_empty() {
                    next_acc_ranges.push(nop_range);
                }
            } else {
                next_acc_ranges.push(op_range);
            }
        }

        next_acc_ranges.sort_by_key(|range| *range.start());

        let mut drain = next_acc_ranges.drain(..);
        let mut current = drain
            .next()
            .expect("must have at least one range remaining");

        for next in drain {
            if next.start() - 1 <= *current.end() {
                current = *current.start()..=*next.end();
            } else {
                acc_ranges.push(current);
                current = next;
            }
        }

        acc_ranges.push(current);
    }

    acc_ranges.into_iter().map(|range| range.count()).sum()
}

pub fn part1(input: &str) -> i64 {
    let insts: Vec<_> = parse_input(input).collect();
    calc_location(&insts, 2026)
}

pub fn part2(input: &str) -> usize {
    let insts: Vec<_> = parse_input(input).collect();
    calc_locations_backwards(&insts, 2026)
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), 3545);
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), 9104620);
}

#[test]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE1), 40);
}

#[test]
fn part2_full() {
    assert_eq!(part2(INPUT), 165945186121400);
}
