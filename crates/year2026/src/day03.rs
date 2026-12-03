use std::collections::BTreeSet;

use helper::{TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day03.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "03", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "03", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

struct Input {
    width: usize,
    height: usize,
    trees: BTreeSet<(usize, usize)>,
}

fn parse_input(input: &str) -> Input {
    let width = input.lines().count();
    let height = input.lines().next().unwrap().chars().count();

    let map = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(col, _)| (row, col))
        })
        .collect();

    Input {
        width,
        height,
        trees: map,
    }
}

pub fn part1(input: &str) -> u32 {
    let input = parse_input(input);
    let size = input.width.min(input.height);

    let mut count = 0;
    for tree in &input.trees {
        let max_size = (size.saturating_sub(tree.0)).min(size.saturating_sub(tree.1));
        for size in 1..max_size {
            if [
                (tree.0 + size, tree.1),
                (tree.0, tree.1 + size),
                (tree.0 + size, tree.1 + size),
            ]
            .iter()
            .all(|pos| input.trees.contains(pos))
            {
                count += 1;
            }
        }
    }

    count
}

pub fn part2(input: &str) -> u32 {
    let input = parse_input(input);
    let size = input.width.min(input.height);

    let mut count = 0;
    for tree in &input.trees {
        let max_size = (size.saturating_sub(tree.0)).min(size.saturating_sub(tree.1));
        for i in 1..max_size {
            for j in 0..=tree.0 {
                if [
                    (tree.0 + i, tree.1 + j),
                    (tree.0 - j, tree.1 + i),
                    (tree.0 + i - j, tree.1 + i + j),
                ]
                .iter()
                .all(|pos| input.trees.contains(pos))
                {
                    count += 1;
                }
            }
        }
    }

    count
}

#[test]
fn part1_example1() {
    const INPUT: &str = "\
        #...#\n\
        .....\n\
        .....\n\
        .....\n\
        #...#\n\
    ";
    assert_eq!(part1(INPUT), 1);
}

#[test]
fn part1_example2() {
    const INPUT: &str = "\
        .#..#\n\
        .....\n\
        .....\n\
        .#..#\n\
        .....\n\
    ";
    assert_eq!(part1(INPUT), 1);
}

#[test]
fn part1_example3() {
    const INPUT: &str = "\
        .....\n\
        .....\n\
        .##..\n\
        .##..\n\
        .....\n\
    ";
    assert_eq!(part1(INPUT), 1);
}

#[test]
fn part1_example4() {
    const INPUT: &str = "\
        #.###\n\
        .##.#\n\
        ##.##\n\
        .#.#.\n\
        .##.#\n\
    ";
    assert_eq!(part1(INPUT), 1);
}

#[test]
fn part1_example5() {
    const INPUT: &str = "\
        #..#\n\
        .##.\n\
        .##.\n\
        #..#\n\
    ";
    assert_eq!(part1(INPUT), 2);
}

#[test]
fn part1_example6() {
    const INPUT: &str = "\
        #...#\n\
        .....\n\
        ..#.#\n\
        .....\n\
        #.#.#\n\
    ";
    assert_eq!(part1(INPUT), 2);
}

#[test]
fn part1_example7() {
    const INPUT: &str = "\
        #...#..\n\
        .......\n\
        ..#...#\n\
        .......\n\
        #...#..\n\
        .......\n\
        ..#...#\n\
    ";
    assert_eq!(part1(INPUT), 2);
}

#[test]
fn part1_example8() {
    const INPUT: &str = "\
        .##..\n\
        .##.#\n\
        .....\n\
        #.##.\n\
        ..##.\n\
    ";
    assert_eq!(part1(INPUT), 2);
}

#[test]
fn part1_example9() {
    const INPUT: &str = "\
        #.#.#\n\
        .....\n\
        #.#.#\n\
        .....\n\
        #.#.#\n\
    ";
    assert_eq!(part1(INPUT), 5);
}

#[test]
fn part1_example10() {
    const INPUT: &str = "\
        #####\n\
        #####\n\
        #####\n\
        #####\n\
        #####\n\
    ";
    assert_eq!(part1(INPUT), 30);
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), 340);
}

#[test]
fn part2_example1() {
    const INPUT: &str = "\
        #...#\n\
        .....\n\
        .....\n\
        .....\n\
        #...#\n\
    ";
    assert_eq!(part2(INPUT), 1);
}

#[test]
fn part2_example2() {
    const INPUT: &str = "\
        .#...\n\
        ....#\n\
        .....\n\
        #....\n\
        ...#.\n\
    ";
    assert_eq!(part2(INPUT), 1);
}

#[test]
fn part2_example3() {
    const INPUT: &str = "\
        ..#..\n\
        .....\n\
        #...#\n\
        .....\n\
        ..#..\n\
    ";
    assert_eq!(part2(INPUT), 1);
}

#[test]
fn part2_example4() {
    const INPUT: &str = "\
        ....#..\n\
        .......\n\
        #......\n\
        .......\n\
        ......#\n\
        .......\n\
        ..#....\n\
    ";
    assert_eq!(part2(INPUT), 1);
}

#[test]
fn part2_example5() {
    const INPUT: &str = "\
        #..#..#\n\
        .......\n\
        .......\n\
        #..#..#\n\
        .......\n\
        .......\n\
        #..#..#\n\
    ";
    assert_eq!(part2(INPUT), 6);
}

#[test]
fn part2_example6() {
    const INPUT: &str = "\
        ..#....\n\
        ....#..\n\
        .#....#\n\
        ...#...\n\
        #....#.\n\
        ..#....\n\
        ....#..\n\
    ";
    assert_eq!(part2(INPUT), 6);
}

#[test]
fn part2_example7() {
    const INPUT: &str = "\
        #.###\n\
        .##.#\n\
        ##.##\n\
        .#.#.\n\
        .##.#\n\
    ";
    assert_eq!(part2(INPUT), 5);
}

#[test]
fn part2_example8() {
    const INPUT: &str = "\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
        #######\n\
    ";
    assert_eq!(part2(INPUT), 196);
}

#[test]
fn part2_full() {
    assert_eq!(part2(INPUT), 1353);
}
