use std::{collections::BTreeMap, iter};

use helper::{TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day02.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "02", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "02", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn dist(self, next: Self) -> u8 {
        let start = self as u8;
        let mut end = next as u8;
        if end <= start {
            end += 6;
        }
        end - start
    }
}

fn parse_input(input: &str) -> impl Iterator<Item = Waypoint> + '_ {
    input.trim().chars().map(|c| match c {
        'r' => Waypoint::Red,
        'o' => Waypoint::Orange,
        'y' => Waypoint::Yellow,
        'g' => Waypoint::Green,
        'b' => Waypoint::Blue,
        'v' => Waypoint::Violet,
        _ => unreachable!(),
    })
}

fn path() -> impl IntoIterator<Item = Waypoint> {
    iter::repeat([
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ])
    .flatten()
}

pub fn part1(input: &str) -> usize {
    let program = parse_input(input);
    let mut path = path().into_iter();
    path.next();

    let mut steps = 0;
    for inst in program {
        steps += (&mut path).take_while(|&p| p != inst).count() + 1;
    }
    steps
}

pub fn part2(input: &str) -> usize {
    let iter = parse_input(input);

    let mut counts = iter.fold(BTreeMap::<_, usize>::new(), |mut acc, next| {
        *acc.entry(next).or_default() += 1;
        acc
    });

    let mut current = Waypoint::Red;
    let mut steps = 0;

    for it in [
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ] {
        let Some(count) = counts.remove(&it) else {
            continue;
        };

        steps += current.dist(it) as usize;
        steps += (count - 1) * 6;

        current = it;
    }

    steps
}

#[test]
fn part1_example1() {
    assert_eq!(part1("obbvb"), 16);
}

#[test]
fn part1_example2() {
    assert_eq!(part1("roygbv"), 11);
}

#[test]
fn part1_example3() {
    assert_eq!(part1("vbgyor"), 30);
}

#[test]
fn part1_example4() {
    assert_eq!(part1("vvvvvv"), 35);
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), 3457);
}

#[test]
fn part2_example1() {
    assert_eq!(part2("rybryb"), 32);
}

#[test]
fn part2_example2() {
    assert_eq!(part2("vrvbvg"), 33);
}

#[test]
fn part2_example3() {
    assert_eq!(part2("groovyyoyo"), 55);
}

#[test]
fn part2_example4() {
    assert_eq!(part2("roygbvroygbvroygbv"), 103);
}

#[test]
fn part2_full() {
    assert_eq!(part2(INPUT), 5581);
}
