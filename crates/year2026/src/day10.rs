use helper::{TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day10.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day10.example1.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "10", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "10", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

fn parse_input(input: &str) -> impl Iterator<Item = u32> + '_ {
    todo!("parse_input WIP");
    std::iter::empty()
}

pub fn part1(input: &str) -> u32 {
    // > Two robots may not simultaneously occupy the same path or shelter.
    // This appears superfluous as the input appears to have robots separated by walls of crystals
    //
    // Plan: for each region run bfs on all robots until each reaches a shelter

    let mut iter = parse_input(input);
    todo!("part1 WIP")
}

pub fn part2(input: &str) -> u32 {
    // Prediction:
    // all robots in a region get the same instructions
    // what is the shortest sequence of instruction
    // that results in all robots being on a shelter

    let mut iter = parse_input(input);
    todo!("part2 WIP")
}

#[test]
#[ignore = "WIP"]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), 28 * 36 * 48);
}

#[test]
#[ignore = "WIP"]
fn part1_full() {
    assert_eq!(part1(INPUT), 1292);
}

#[test]
#[ignore = "WIP"]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE1), 5);
}

#[test]
#[ignore = "WIP"] 
fn part2_full() {
    assert_eq!(part2(INPUT), 1262);
}
