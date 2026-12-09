use std::collections::{BTreeMap, BTreeSet};

use helper::{Direction, Position, TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day09.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day09.example1.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE2: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day09.example2.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE3: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day09.example3.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "09", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "09", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

#[derive(Debug, Clone, Copy)]
enum Tile {
    Blocked,
    Damaged,
    Vertical,
    Horizontal,
    DR,
    DL,
    UR,
    UL,
}

impl Tile {
    fn connects(&self, dir: Direction) -> Option<bool> {
        match (self, dir) {
            (Tile::Damaged, _) => None,
            (Tile::Vertical, Direction::Up)
            | (Tile::Vertical, Direction::Down)
            | (Tile::Horizontal, Direction::Left)
            | (Tile::Horizontal, Direction::Right)
            | (Tile::DR, Direction::Down)
            | (Tile::DR, Direction::Right)
            | (Tile::DL, Direction::Down)
            | (Tile::DL, Direction::Left)
            | (Tile::UR, Direction::Up)
            | (Tile::UR, Direction::Right)
            | (Tile::UL, Direction::Up)
            | (Tile::UL, Direction::Left) => Some(true),
            _ => Some(false),
        }
    }

    fn cost(&self) -> u64 {
        match self {
            Tile::Blocked => 0,
            Tile::Damaged => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::DR => 5,
            Tile::DL => 7,
            Tile::UR => 11,
            Tile::UL => 13,
        }
    }

    fn is_damaged(&self) -> bool {
        matches!(self, Tile::Damaged)
    }
}

struct Board {
    tiles: BTreeMap<Position<isize, 2>, Tile>,
}

impl Board {
    fn get(&self, pos: &Position<isize, 2>) -> Tile {
        self.tiles.get(pos).copied().unwrap_or(Tile::Blocked)
    }

    fn calculate_cost(&self) -> u64 {
        self.tiles
            .iter()
            .map(|(pos, tile)| tile.cost() * position_multiplier(pos))
            .sum()
    }

    #[allow(dead_code)]
    fn print_board(&self) {
        for row in 0.. {
            if !self.tiles.contains_key(&Position { coords: [0, row] }) {
                break;
            }

            for column in 0.. {
                let Some(tile) = self.tiles.get(&Position {
                    coords: [column, row],
                }) else {
                    break;
                };

                let c = match tile {
                    Tile::Blocked => '#',
                    Tile::Damaged => '.',
                    Tile::Vertical => '|',
                    Tile::Horizontal => '-',
                    Tile::DR => 'F',
                    Tile::DL => '7',
                    Tile::UR => 'L',
                    Tile::UL => 'J',
                };

                print!("{c}");
            }
            println!()
        }
    }

    fn deduce_tiles(&mut self) {
        let mut todo = BTreeSet::from_iter(
            self.tiles
                .iter()
                .filter(|(_, tile)| tile.is_damaged())
                .map(|(pos, _)| *pos),
        );

        while let Some(pos) = todo.pop_first() {
            let [u, r, d, l] = Direction::EACH.map(|dir| self.get(&pos.apply(dir)).connects(-dir));

            let new_tile = match (u, l, d, r) {
                (Some(false), Some(false), _, _) | (_, _, Some(true), Some(true)) => Some(Tile::DR),
                (Some(false), _, _, Some(false)) | (_, Some(true), Some(true), _) => Some(Tile::DL),
                (_, Some(false), Some(false), _) | (Some(true), _, _, Some(true)) => Some(Tile::UR),
                (_, _, Some(false), Some(false)) | (Some(true), Some(true), _, _) => Some(Tile::UL),
                (Some(false), _, Some(false), _) | (_, Some(true), _, Some(true)) => {
                    Some(Tile::Horizontal)
                }
                (_, Some(false), _, Some(false)) | (Some(true), _, Some(true), _) => {
                    Some(Tile::Vertical)
                }
                _ => None,
            };

            if let Some(tile) = new_tile {
                *self.tiles.get_mut(&pos).unwrap() = tile;

                for neighbor in Direction::EACH.map(|dir| pos.apply(dir)) {
                    if self.get(&neighbor).is_damaged() {
                        todo.insert(neighbor);
                    }
                }
            }
        }
    }

    fn fully_deduce_tiles(&mut self) {
        // run simple deduce first
        self.deduce_tiles();
    }
}

fn parse_input(input: &str) -> Board {
    let tiles = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars().enumerate().map(move |(column, c)| {
                let tile = match c {
                    '#' => Tile::Blocked,
                    '.' => Tile::Damaged,
                    '|' => Tile::Vertical,
                    '-' => Tile::Horizontal,
                    'F' => Tile::DR,
                    '7' => Tile::DL,
                    'L' => Tile::UR,
                    'J' => Tile::UL,
                    _ => unreachable!(),
                };
                (
                    Position {
                        coords: [column as isize, row as isize],
                    },
                    tile,
                )
            })
        })
        .collect();
    Board { tiles }
}

fn position_multiplier(pos: &Position<isize, 2>) -> u64 {
    1 + pos.coords[1] as u64 + 1000 * pos.coords[0] as u64
}

pub fn part1(input: &str) -> u64 {
    let mut map = parse_input(input);
    map.deduce_tiles();
    map.calculate_cost()
}

pub fn part2(input: &str) -> u64 {
    let mut map = parse_input(input);
    map.fully_deduce_tiles();
    map.calculate_cost()
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), 290521);
}

#[test]
fn part1_example2() {
    assert_eq!(part1(INPUT_EXAMPLE2), 50104);
}

#[test]
fn part1_example3() {
    assert_eq!(part1(INPUT_EXAMPLE3), 1853455);
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), 8028130631);
}

#[test]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE1), 662985);
}

#[test]
fn part2_example3() {
    assert_eq!(part2(INPUT_EXAMPLE3), 2663193);
}

#[test]
fn part2_full() {
    assert_eq!(part2(INPUT), 1262);
}
