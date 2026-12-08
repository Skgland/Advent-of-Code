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

    fn generate(&self) -> String {
        let base = Input {
            seed: self.seed,
            start: 1,
            length: self.seed.len() * 2,
        }
        .simple_generate();

        (self.start - 1..self.start - 1 + self.length)
            .map(|idx| comes_from(self.seed.len(), idx))
            .map(|idx| &base[idx..idx + 1])
            .collect()
    }
}

// calculate from which seed index an actual index comes from
fn comes_from(seed_len: usize, mut idx: usize) -> usize {
    while seed_len <= idx {
        // find largest n such that
        // seed_len + (n+1)*n / 2 < idx
        // (n+1) * n / 2 < idx - seed_len
        // (n+1) * n  < (idx - seed_len) * 2
        // n² + n  < (idx - seed_len) * 2
        // pq-Formel
        // (-1 + sqrt(1 + 4 * (idx - seed_len) * 2)) / 2
        // (sqrt(1 + 8 * (idx - seed_len)) - 1) / 2

        let n = (((idx - seed_len) * 8 + 1).isqrt() - 1) / 2;

        let prev_end = seed_len + (n + 1) * n / 2;
        idx = 2 * n - (idx - prev_end);
    }
    idx
}

#[test]
fn comes_from_test() {
    const CASES: &[(usize, usize, usize)] = &[
        (8, 0, 0),
        (8, 1, 1),
        (8, 2, 2),
        (8, 3, 3),
        (8, 4, 4),
        (8, 5, 5),
        (8, 6, 6),
        (8, 7, 7),
        (8, 8, 0),
        (8, 9, 2),
        (8, 10, 1),
        (8, 11, 4),
        (8, 12, 3),
        (8, 13, 2),
        (8, 14, 6),
        (8, 15, 5),
        (8, 16, 4),
        (8, 17, 3),
        (8, 18, 0 /* 18 -> 8 -> 0*/),
        (8, 19, 7),
        (8, 20, 6),
        (8, 21, 5),
        (8, 22, 4),
    ];

    for &(seed_len, start_idx, end_idx) in CASES {
        let result = comes_from(seed_len, start_idx);
        assert_eq!(
            result, end_idx,
            "for seed length {seed_len} {start_idx} should map to {end_idx} but got {result} instead"
        )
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

pub fn part1_alt(input: &str) -> String {
    parse_input(input).generate()
}

pub fn part2(input: &str) -> String {
    let mut input = parse_input(input);
    input.start += 100_000_000_000_000;
    input.generate()
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), "dceacbed");
}

#[test]
fn part1_example_alt() {
    // use impl from part 2 to calculate result for part 1
    assert_eq!(part1_alt(INPUT_EXAMPLE1), "dceacbed");
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), "fhbfdbswfdtvswfh");
}

#[test]
fn part1_full_alt() {
    assert_eq!(part1_alt(INPUT), "fhbfdbswfdtvswfh");
}

#[test]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE1), "edebcaac");
}

#[test]
fn part2_full() {
    assert_eq!(part2(INPUT), "ssbdfhbtvfwsbdhb");
}
