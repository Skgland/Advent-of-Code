use helper::{TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day04.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day04.example1.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE2: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day04.example2.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "04", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "04", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

fn parse_template(input: &str) -> Vec<Option<char>> {
    input
        .chars()
        .map(|c| if c == '?' { None } else { Some(c) })
        .collect()
}

pub fn min_instr_count(template: &[Option<char>]) -> usize {
    'outer: for inst_count in 1..template.len() {
        let mut base = template[..inst_count].to_vec();

        for chunk in &mut template.chunks(inst_count) {
            for (b, t) in base.iter_mut().zip(chunk) {
                match (b, t) {
                    (Some(b), Some(t)) => {
                        if b != t {
                            continue 'outer;
                        }
                    }
                    (b @ None, Some(t)) => {
                        *b = Some(*t);
                    }
                    (Some(_), None) | (None, None) => {}
                }
            }
        }

        return inst_count;
    }

    template.len()
}

pub fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|t| min_instr_count(&parse_template(t)))
        .sum()
}

pub fn part2(input: &str) -> usize {
    min_instr_count(&parse_template(&input.replace("\n", "")))
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), 3 + 2 + 5 + 4 + 1 + 1);
}

#[test]
fn part1_example2() {
    assert_eq!(part1("rgbrgbrgbr"), 3);
}

#[test]
fn part1_example3() {
    assert_eq!(part1("?rv"), 2);
}

#[test]
fn part1_example4() {
    assert_eq!(part1("o??v???y"), 5);
}

#[test]
fn part1_example5() {
    assert_eq!(part1("??bg?v??"), 4);
}

#[test]
fn part1_example6() {
    assert_eq!(part1("??b?????"), 1);
}

#[test]
fn part1_example7() {
    assert_eq!(part1("???"), 1);
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), 7862);
}

#[test]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE2), 16);
}

#[test]
fn part2_full() {
    assert_eq!(part2(INPUT), 1749);
}
