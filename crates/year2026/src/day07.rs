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

#[derive(Debug, Clone, Copy, Eq)]
struct UnorderedPair<'input> {
    a: &'input str,
    b: &'input str,
}

impl PartialEq for UnorderedPair<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl PartialOrd for UnorderedPair<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for UnorderedPair<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        BTreeSet::from([self.a, self.b]).cmp(&BTreeSet::from([other.a, other.b]))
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
        pair: UnorderedPair<'input>,
    },
    OppositeOf {
        opponent: &'input str,
        middle: &'input str,
    },
}

struct Input<'input> {
    point_descs: BTreeMap<&'input str, BTreeSet<LocDesc<'input>>>,
}

fn parse_input<'input>(input: &'input str) -> Input<'input> {
    let mut nodes: BTreeMap<&str, BTreeSet<LocDesc<'_>>> = BTreeMap::new();

    let mut descs: BTreeMap<LocDesc<'_>, &str> = BTreeMap::new();

    let mut todo: Vec<_> = input.lines().map(|line| parse_line(line)).collect();

    while let Some((node, desc)) = todo.pop() {
        nodes.entry(node).or_default().insert(desc);
        if let Some(old) = descs.insert(desc, node) {
            nodes.entry(old).or_default().insert(LocDesc::Offset {
                relative_to: node,
                offset: Position { coords: [0; 2] },
            });
            nodes.entry(node).or_default().insert(LocDesc::Offset {
                relative_to: old,
                offset: Position { coords: [0; 2] },
            });
        }

        match desc {
            LocDesc::At(_) => {}
            LocDesc::Offset {
                relative_to,
                offset,
            } => {
                nodes
                    .entry(relative_to)
                    .or_default()
                    .insert(LocDesc::Offset {
                        relative_to: node,
                        offset: -offset,
                    });
            }
            LocDesc::Between { pair } => {
                todo.push((
                    pair.a,
                    LocDesc::OppositeOf {
                        opponent: pair.b,
                        middle: node,
                    },
                ));
                todo.push((
                    pair.b,
                    LocDesc::OppositeOf {
                        opponent: pair.a,
                        middle: node,
                    },
                ));
            }
            LocDesc::OppositeOf { .. } => {}
        }
    }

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
            pair: UnorderedPair { a, b },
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
    let mut visited = BTreeSet::new();
    let mut todo = vec![node];

    'outer: while let Some(node) = todo.pop() {
        let new = visited.insert(node);
        if resolved.contains_key(node) {
            continue;
        }

        let descs = &input.point_descs[node];

        let mut readded = false;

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
                        if !visited.contains(relative_to) {
                            if !readded {
                                todo.push(node);
                                readded = true;
                            }
                            todo.push(relative_to);
                        }
                    }
                }
                LocDesc::Between { pair } => match (resolved.get(pair.a), resolved.get(pair.b)) {
                    (None, None) => {
                        if !visited.contains(pair.a) && !visited.contains(pair.b) {
                            if !readded {
                                todo.push(node);
                                readded = true;
                            }
                            todo.push(pair.a);
                            todo.push(pair.b);
                        }
                    }
                    (None, Some(_)) => {
                        if !visited.contains(pair.b) {
                            if !readded {
                                todo.push(node);
                                readded = true;
                            }
                            todo.push(pair.b);
                        }
                    }
                    (Some(_), None) => {
                        if !visited.contains(pair.a) {
                            if !readded {
                                todo.push(node);
                                readded = true;
                            }
                            todo.push(pair.a);
                        }
                    }
                    (Some(&a_loc), Some(&b_loc)) => {
                        resolved.insert(node, a_loc.middle(b_loc));
                        continue 'outer;
                    }
                },
                LocDesc::OppositeOf { opponent, middle } => {
                    match (resolved.get(opponent), resolved.get(middle)) {
                        (None, None) => {
                            if !visited.contains(opponent) && !visited.contains(middle) {
                                if !readded {
                                    todo.push(node);
                                    readded = true;
                                }
                                todo.push(opponent);
                                todo.push(middle);
                            }
                        }
                        (None, Some(_)) => {
                            if !visited.contains(middle) {
                                if !readded {
                                    todo.push(node);
                                    readded = true;
                                }
                                todo.push(middle);
                            }
                        }
                        (Some(_), None) => {
                            if !visited.contains(opponent) {
                                if !readded {
                                    todo.push(node);
                                    readded = true;
                                }
                                todo.push(opponent);
                            }
                        }
                        (Some(&a_loc), Some(&b_loc)) => {
                            resolved.insert(node, a_loc.middle(b_loc));
                            continue 'outer;
                        }
                    }
                }
            }
        }

        if !new {
            println!("node {} not resolved on second visit", node);
        }
    }

    resolved[node]
}

pub fn part1(input: &str) -> String {
    let input = parse_input(input);
    let pos = find("SHOVEL", &input);
    format!("{},{}", pos.coords[0], pos.coords[1])
}

pub fn part2(input: &str) -> String {
    let input = parse_input(input);
    let pos = find("X", &input);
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
#[ignore = "WIP"]
fn part2_full() {
    assert_eq!(part2(INPUT), "");
}
