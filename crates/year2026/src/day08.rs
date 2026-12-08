use helper::{TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day08.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day08.example1.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "08", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "08", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

struct Input<'input> {
    seed: &'input str,
    start: usize,
    length: usize,
}

impl Input<'_> {
    fn simple_generate(&self) -> String {
        assert!(self.seed.is_ascii());

        let mut password = self.seed.to_string();

        let target_length = self.start - 1 + self.length;

        let mut start = 0;

        while password.len() < target_length {
            let mut part: String = password
                .chars()
                .cycle()
                .skip(start)
                .take(start + 1)
                .collect();
            // safety: we asserted that the seed is ascii so this is fine
            unsafe { part.as_bytes_mut() }.reverse();

            password += &part;
            start += 1;
        }

        password[self.start - 1..target_length].to_string()
    }
}

fn parse_input<'input>(input: &'input str) -> Input<'input> {
    let mut lines = input.lines();
    let [seed, start, length] = [
        lines.next().unwrap(),
        lines.next().unwrap(),
        lines.next().unwrap(),
    ];

    Input {
        seed: seed.strip_prefix("Seed: ").unwrap(),
        start: start
            .strip_prefix("Password start: ")
            .unwrap()
            .parse()
            .unwrap(),
        length: length
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap(),
    }
}

pub fn part1(input: &str) -> String {
    parse_input(input).simple_generate()
}

pub fn part2(input: &str) -> String {
    let mut iter = parse_input(input);
    todo!("part2 WIP")
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), "dceacbed");
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), "fhbfdbswfdtvswfh");
}

#[test]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE1), "edebcaac");
}

#[test]
fn part2_full() {
    assert_eq!(part2(INPUT), "");
}
