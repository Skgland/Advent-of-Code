use std::collections::{BTreeMap, BTreeSet};

use helper::{Position, TASKS, Task, UnorderedPair};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day12.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day12.example1.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "12", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "12", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

struct Schematic {
    // observation all rooms appear to be the same square size
    // the size of the rooms appears to be odd (so that the door can be in the center)
    room_size: usize,
    rooms: BTreeMap<char, Room>,
}

struct Room {
    // all empty positions
    mundane: BTreeSet<Position<usize, 2>>,
    recursive: BTreeMap<Position<usize, 2>, char>,
}

fn parse_input(input: &str) -> Schematic {
    let room_size = input.lines().nth(2).unwrap().chars().count();

    let mut schema = Schematic {
        room_size,
        rooms: BTreeMap::new(),
    };

    let mut lines = input.lines();
    while let Some(line) = lines.next() {
        let name = dbg!(line)
            .strip_circumfix(r#"Room ""#, r#"":"#)
            .unwrap()
            .chars()
            .next()
            .unwrap();

        lines.next().unwrap();

        let recursive = (&mut lines)
            .take_while(|line| !line.is_empty())
            .enumerate()
            .flat_map(|(row, line)| {
                line.chars().enumerate().map(move |(column, c)| {
                    (
                        Position {
                            coords: [column, row],
                        },
                        c,
                    )
                })
            })
            .collect();

        let mundane = (&mut lines)
            .take_while(|line| !line.is_empty())
            .enumerate()
            .flat_map(|(row, line)| {
                line.chars().enumerate().filter_map(move |(column, c)| {
                    (c == '.').then_some(Position {
                        coords: [column, row],
                    })
                })
            })
            .collect();

        _ = lines.next();
        schema.rooms.insert(name, Room { mundane, recursive });
    }

    schema
}

// char: which room
// UnorderedPair of Positions start/end Position in the room
//   - entrances on adjacent rooms need to line up to be usable
//   - dead end entrances aren't recorded as they have no OTHER entrance they can reach (missing the second position of the pair)
//
// For a 3x3 room schematic (r) we will actually use a 7x7 grid of coordinates (c)
//
//          c c c
//         crcrcrc
// rrr      c c c
// rrr  -> crcrcrc
// rrr      c c c
//         crcrcrc
//          c c c
//

type RoomCache = BTreeMap<UnorderedPair<Position<usize, 2>>, u64>;
type DijkstraCache = BTreeMap<char, RoomCache>;

fn nested_dijkstra(schema: &Schematic, recursion: u8) -> u64 {
    // fill the initial dists map (i.e. recursion level -1, level 0 is mundane) with distances of 1
    //  c
    // c.c
    //  c
    // scaled up so we can use a uniform scaling between recursion levels
    let middle = schema.room_size;
    let other_side = schema.room_size * 2 + 1;

    let left = Position {
        coords: [0, middle],
    };
    let right = Position {
        coords: [other_side, middle],
    };
    let up = Position {
        coords: [middle, 0],
    };
    let down = Position {
        coords: [middle, other_side],
    };

    let pairs = [
        UnorderedPair([left, right]),
        UnorderedPair([left, up]),
        UnorderedPair([left, down]),
        UnorderedPair([right, up]),
        UnorderedPair([right, down]),
        UnorderedPair([up, down]),
    ];

    let mut dists: DijkstraCache = BTreeMap::new();
    for pos_pair in pairs {
        dists.entry('.').or_default().insert(pos_pair, 1);
    }

    for _level in 0..=recursion {
        dists = recursive_dijkstra(schema, &dists);
    }

    let room_dists = dists.get(&'T').unwrap();

    let max_column = schema.room_size * 2 + 1;
    let min_dist = room_dists
        .iter()
        .filter(|pair| {
            let doorway1 = pair.0.0[0];
            let doorway2 = pair.0.0[1];

            UnorderedPair([0, max_column])
                == UnorderedPair([doorway1.coords[0], doorway2.coords[0]])
        })
        .map(|(_, &val)| val)
        .min()
        .unwrap();

    // subtracting 1 as we start in the entrance of the first room so need to move one step fewer
    min_dist - 1
}

fn recursive_dijkstra(schema: &Schematic, dists: &DijkstraCache) -> DijkstraCache {
    let mut cache = DijkstraCache::new();

    for (name, room) in &schema.rooms {}

    cache
}

pub fn part1(input: &str) -> u64 {
    // observation: there appears to always be a single door on each wall in the center of each wall
    // note: this doesn't work for recursive rooms
    let schema = parse_input(input);
    dbg!(schema.room_size);
    nested_dijkstra(&schema, 8)
}

pub fn part2(input: &str) -> u32 {
    let mut iter = parse_input(input);
    todo!("part2 WIP")
}

#[test]
#[ignore = "WIP"]
fn part1_example0() {
    assert_eq!(nested_dijkstra(&parse_input(INPUT_EXAMPLE1), 1), 40);
}

#[test]
#[ignore = "WIP"]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), 19472200);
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
