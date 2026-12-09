use std::collections::{BTreeMap, BTreeSet};

use helper::{Position, TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day07.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day07.example1.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "07", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "07", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

#[derive(Debug, Clone, Copy)]
struct UnorderedPair<T>([T; 2]);

impl<T: Ord> Eq for UnorderedPair<T> {}

impl<T: Ord> PartialEq for UnorderedPair<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl<T: Ord> PartialOrd for UnorderedPair<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord> Ord for UnorderedPair<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        BTreeSet::from([&self.0[0], &self.0[1]]).cmp(&BTreeSet::from([&other.0[0], &other.0[1]]))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum LocDesc<'input> {
    At(Position<isize, 2>),
    Offset {
        relative_to: &'input str,
        offset: Position<isize, 2>,
    },
    Between {
        pair: UnorderedPair<&'input str>,
    },
}

struct Input<'input> {
    point_descs: BTreeMap<&'input str, BTreeSet<LocDesc<'input>>>,
}

fn parse_input<'input>(input: &'input str) -> Input<'input> {
    let nodes = input.lines().map(|line| parse_line(line)).fold(
        BTreeMap::<&str, BTreeSet<_>>::new(),
        |mut acc, (node, desc)| {
            acc.entry(node).or_default().insert(desc);
            acc
        },
    );

    Input { point_descs: nodes }
}

fn parse_line(line: &str) -> (&str, LocDesc<'_>) {
    let (name, loc) = line.split_once(" is ").unwrap();

    let loc = if let Some(coord) = loc.strip_prefix("at ") {
        let (x, y) = coord.split_once(',').unwrap();

        LocDesc::At(Position {
            coords: [x.parse().unwrap(), y.parse().unwrap()],
        })
    } else if let Some(a_and_b) = loc.strip_prefix("between ") {
        let (a, b) = a_and_b.split_once(" and ").unwrap();
        LocDesc::Between {
            pair: UnorderedPair([a, b]),
        }
    } else if let Some((offset, node)) = loc.split_once(" from ") {
        let (x, y) = offset.split_once(',').unwrap();
        LocDesc::Offset {
            relative_to: node,
            offset: Position {
                coords: [x.parse().unwrap(), y.parse().unwrap()],
            },
        }
    } else {
        unreachable!()
    };

    (name, loc)
}

fn find(node: &str, input: &Input) -> Position<isize, 2> {
    let mut resolved = BTreeMap::<&str, _>::new();
    let mut todo = vec![node];

    'outer: while let Some(node) = todo.pop() {
        if resolved.contains_key(node) {
            continue;
        }

        let descs = &input.point_descs[node];
        for desc in descs {
            match desc {
                LocDesc::At(position) => {
                    resolved.insert(node, *position);
                    continue 'outer;
                }
                LocDesc::Offset {
                    relative_to,
                    offset,
                } => {
                    if let Some(loc) = resolved.get(relative_to) {
                        resolved.insert(node, *loc + *offset);
                        continue 'outer;
                    } else {
                        todo.push(node);
                        todo.push(relative_to);
                    }
                }
                LocDesc::Between { pair } => {
                    match (resolved.get(pair.0[0]), resolved.get(pair.0[1])) {
                        (None, None) => {
                            todo.push(node);
                            todo.push(pair.0[0]);
                            todo.push(pair.0[1]);
                        }
                        (None, Some(_)) => {
                            todo.push(node);
                            todo.push(pair.0[1]);
                        }
                        (Some(_), None) => {
                            todo.push(node);
                            todo.push(pair.0[0]);
                        }
                        (Some(&a_loc), Some(&b_loc)) => {
                            resolved.insert(node, a_loc.middle(b_loc));
                            continue 'outer;
                        }
                    }
                }
            }
        }
    }

    resolved[node]
}

fn solve(_node: &str, _input: &Input) -> Position<isize, 2> {
    todo!()
}

pub fn part1(input: &str) -> String {
    let input = parse_input(input);
    let pos = find("SHOVEL", &input);
    format!("{},{}", pos.coords[0], pos.coords[1])
}

pub fn part2(input: &str) -> String {
    let input = parse_input(input);
    let pos = solve("X", &input);
    format!("{},{}", pos.coords[0], pos.coords[1])
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), "10185,13797");
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), "15794,14080");
}

#[test]
#[ignore = "Skipped"]
// solving an equation system should be simple in prolog
// but I don't want to read scryer as I just removed it to reduce compile time :(
// and I don't feal like writing a solver in rust
fn part2_full() {
    assert_eq!(part2(INPUT), "");
}
