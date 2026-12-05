use std::collections::BTreeSet;

use helper::{TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day05.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day05.example1.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "05", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "05", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

type Number = u32;

#[derive(Debug, Clone, Copy)]
enum Button<'input> {
    Concat(Number),
    Multiply(Number),
    Divide(Number),
    Replace(char, &'input str),
    Octalize,
}

impl<'a> Button<'a> {
    fn apply(self, val: Number) -> Number {
        let res = match self {
            Button::Concat(digit) => val * 10 + digit,
            Button::Multiply(digit) => val * digit,
            Button::Divide(digit) => val / digit,
            Button::Replace(old, new) => val.to_string().replace(old, &new).parse().unwrap(),
            Button::Octalize => format!("{val:o}").parse().unwrap(),
        };
        if res > 9999 { val } else { res }
    }

    fn parse(input: &'a str) -> Result<Self, &'static str> {
        let decl = input
            .strip_circumfix('[', ']')
            .ok_or("missing surrounding []")?;
        let button = if decl == "oct" {
            Button::Octalize
        } else if decl == "bksp" {
            Button::Divide(10)
        } else if let Some((prefix, suffix)) = decl.split_once("->") {
            debug_assert_eq!(prefix.chars().count(), 1);
            Button::Replace(
                prefix.chars().next().ok_or("empty prefix for replace")?,
                suffix,
            )
        } else if let Some(factor) = decl.strip_prefix('*') {
            Button::Multiply(
                factor
                    .parse()
                    .map_err(|_| "failed to parse factor for multiply")?,
            )
        } else if let Some(divisor) = decl.strip_prefix('/') {
            Button::Divide(
                divisor
                    .parse()
                    .map_err(|_| "failed to parse divisor for divide")?,
            )
        } else {
            Button::Concat(
                decl.parse()
                    .map_err(|_| "failed to parse value for concat")?,
            )
        };
        Ok(button)
    }
}

fn parse_input<'input>(input: &'input str) -> impl Iterator<Item = Button<'input>> + 'input {
    input
        .trim()
        .split(' ')
        .map(|decl| Button::parse(decl).unwrap())
}

fn apply_round(buttons: &[Button<'_>], found: &mut BTreeSet<u32>, todo: &mut BTreeSet<u32>) {
    for val in std::mem::take(todo) {
        for button in buttons {
            let next = button.apply(val);
            if found.insert(next) {
                todo.insert(next);
            }
        }
    }
}

pub fn part1(input: &str) -> u32 {
    let buttons: Vec<_> = parse_input(input).collect();
    let mut found = BTreeSet::from([0]);
    let mut todo = BTreeSet::from([0]);

    for _ in 0..3 {
        apply_round(&buttons, &mut found, &mut todo);
    }

    found.iter().sum()
}

pub fn part2(input: &str) -> u32 {
    let buttons: Vec<_> = parse_input(input).collect();
    let mut found = BTreeSet::from([0]);
    let mut todo = BTreeSet::from([0]);

    while !todo.is_empty() {
        apply_round(&buttons, &mut found, &mut todo);
    }

    found.iter().sum()
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), 4268);
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), 17847);
}

#[test]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE1), 35332647);
}

#[test]
fn part2_full() {
    assert_eq!(part2(INPUT), 44938430);
}
