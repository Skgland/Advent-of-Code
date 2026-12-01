use std::collections::{BTreeMap, BinaryHeap};

use helper::{TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day01.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day01.example1.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "01", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "01", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

fn parse_input(input: &str) -> impl Iterator<Item = u32> + '_ {
    input.lines().map(|line| line.parse().unwrap())
}

pub fn part1(input: &str) -> u32 {
    sorted_ids(input).iter().rev().take(3).product()
}

fn sorted_ids(input: &str) -> Vec<u32> {
    let mut id_counts: Vec<_> = parse_input(input)
        .fold(BTreeMap::<_, usize>::new(), |mut acc, next| {
            *acc.entry(next).or_default() += 1;
            acc
        })
        .into_iter()
        .collect();

    id_counts.sort_by_key(|&(_, c)| c);
    id_counts.into_iter().map(|(id, _)| id).collect()
}

pub fn part2(input: &str) -> u32 {
    sorted_ids(input).iter().take(3).product()
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), 76 * 57 * 43);
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), 273992372);
}

#[test]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE1), 45 * 78 * 55);
}

#[test]
fn part2_full() {
    assert_eq!(part2(INPUT), 100606968);
}
