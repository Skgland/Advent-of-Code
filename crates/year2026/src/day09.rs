use std::{
    collections::{BTreeMap, BTreeSet},
    ops::ControlFlow,
    sync::LazyLock,
};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    const TRACES: [Tile; 6] = [
        Tile::Vertical,
        Tile::Horizontal,
        Tile::DR,
        Tile::DL,
        Tile::UR,
        Tile::UL,
    ];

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

    fn implied_tile(
        u: Option<bool>,
        r: Option<bool>,
        d: Option<bool>,
        l: Option<bool>,
    ) -> Option<Tile> {
        match (u, l, d, r) {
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
        }
    }

    fn is_compatible(
        &self,
        u: Option<bool>,
        r: Option<bool>,
        d: Option<bool>,
        l: Option<bool>,
    ) -> bool {
        match (self, u, r, d, l) {
            // three forced connections is impossible/invalid
            (_, _, Some(true), Some(true), Some(true))
            | (_, Some(true), _, Some(true), Some(true))
            | (_, Some(true), Some(true), _, Some(true))
            | (_, Some(true), Some(true), Some(true), _) => {
                panic!("three forced connections are impossible")
            }
            // damaged is never a desired target
            (Tile::Damaged, _, _, _, _) => {
                unreachable!("damaged should never be in the options set")
            }
            (Tile::Blocked, Some(true), _, _, _)
            | (Tile::Blocked, _, Some(true), _, _)
            | (Tile::Blocked, _, _, Some(true), _)
            | (Tile::Blocked, _, _, _, Some(true))
            | (Tile::Vertical, Some(false), _, _, _)
            | (Tile::Vertical, _, _, Some(false), _)
            | (Tile::Vertical, _, Some(true), _, _)
            | (Tile::Vertical, _, _, _, Some(true))
            | (Tile::Horizontal, _, Some(false), _, _)
            | (Tile::Horizontal, _, _, _, Some(false))
            | (Tile::Horizontal, Some(true), _, _, _)
            | (Tile::Horizontal, _, _, Some(true), _)
            | (Tile::DR, _, Some(false), _, _)
            | (Tile::DR, _, _, Some(false), _)
            | (Tile::DR, Some(true), _, _, _)
            | (Tile::DR, _, _, _, Some(true))
            | (Tile::DL, _, _, Some(false), _)
            | (Tile::DL, _, _, _, Some(false))
            | (Tile::DL, Some(true), _, _, _)
            | (Tile::DL, _, Some(true), _, _)
            | (Tile::UR, Some(false), _, _, _)
            | (Tile::UR, _, Some(false), _, _)
            | (Tile::UR, _, _, Some(true), _)
            | (Tile::UR, _, _, _, Some(true))
            | (Tile::UL, Some(false), _, _, _)
            | (Tile::UL, _, _, _, Some(false))
            | (Tile::UL, _, Some(true), _, _)
            | (Tile::UL, _, _, Some(true), _) => false,
            _ => true,
        }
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

            let new_tile = Tile::implied_tile(u, r, d, l);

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

    fn to_abstract_board(&self) -> AbstractBoard {
        let possible_connections: BTreeMap<_, _> = self
            .tiles
            .iter()
            .map(|(pos, tile)| {
                let options = match tile {
                    Tile::Blocked => BTreeSet::from([Tile::Blocked]),
                    Tile::Damaged => BTreeSet::from(Tile::TRACES),
                    trace => BTreeSet::from([*trace]),
                };
                (*pos, options)
            })
            .collect();

        AbstractBoard {
            tiles: possible_connections,
        }
    }

    fn is_valid(&self) -> bool {
        self.is_undamaged() && self.is_one_circuit()
    }

    fn is_undamaged(&self) -> bool {
        self.tiles.values().all(|tile| !tile.is_damaged())
    }

    fn is_one_circuit(&self) -> bool {
        todo!()
    }
}

#[derive(Debug, Clone)]
struct AbstractBoard {
    tiles: BTreeMap<Position<isize, 2>, BTreeSet<Tile>>,
}

static BLOCKED_SET: LazyLock<BTreeSet<Tile>> = LazyLock::new(|| BTreeSet::from([Tile::Blocked]));

impl AbstractBoard {
    fn fully_deduce_tiles(&mut self) -> Board {
        if self.deduce_tiles().is_break() {
            panic!("initial board is impossible")
        };

        if self.is_completed() {
            let board = self.to_board();
            assert!(board.is_valid());
            return board;
        }

        let (&pos, opts) = self.tiles.iter().find(|(_, opts)| opts.len() > 1).unwrap();
        let mut todo = vec![(self.clone(), pos, opts.clone())];

        loop {
            let todos = todo.len();
            let Some((board, pos, opts)) = todo.first_mut() else {
                break;
            };

            dbg!(todos, opts.len());

            let Some(opt) = opts.pop_first() else {
                todo.pop();
                continue;
            };

            let mut board = board.clone();
            *board.tiles.get_mut(pos).unwrap() = BTreeSet::from([opt]);

            if board.deduce_tiles().is_break() {
                continue;
            }

            if board.is_completed() {
                let board = self.to_board();
                if !board.is_valid() {
                    continue;
                }
                return board;
            }

            let (&pos, opts) = self.tiles.iter().find(|(_, opts)| opts.len() > 1).unwrap();
            todo.push((board, pos, opts.clone()));
        }

        panic!("out of options")
    }

    fn deduce_tiles(&mut self) -> ControlFlow<(), ()> {
        let mut todo: BTreeSet<_> = self
            .tiles
            .iter()
            .filter(|(_, opts)| opts.len() > 1)
            .map(|(pos, _)| *pos)
            .collect();

        while let Some(pos) = todo.pop_first() {
            let mut impossible = false;
            let [u, r, d, l] = Direction::EACH.map(|dir| {
                let neighbor_options = self.tiles.get(&pos.apply(dir)).unwrap_or(&*BLOCKED_SET);

                let mut connectable = false;
                let mut disconnectable = false;

                for tile in neighbor_options {
                    match tile.connects(-dir) {
                        Some(true) => connectable = true,
                        Some(false) => disconnectable = true,
                        None => {
                            connectable = true;
                            disconnectable = true;
                            break;
                        }
                    }
                }

                match (connectable, disconnectable) {
                    (true, true) => None,
                    (true, false) => Some(true),
                    (false, true) => Some(false),
                    (false, false) => {
                        impossible = true;
                        None
                    }
                }
            });

            if impossible {
                return ControlFlow::Break(());
            }

            let mut any_removed = false;
            self.tiles.get_mut(&pos).unwrap().retain(|tile| {
                let compatible = tile.is_compatible(u, r, d, l);
                any_removed |= !compatible;
                compatible
            });

            if any_removed {
                for neighbor_pos in Direction::EACH.map(|dir| pos.apply(dir)) {
                    if self
                        .tiles
                        .get(&neighbor_pos)
                        .is_some_and(|opts| opts.len() > 1)
                    {
                        todo.insert(neighbor_pos);
                    }
                }
            }
        }

        ControlFlow::Continue(())
    }

    fn is_completed(&self) -> bool {
        self.tiles.values().all(|opts| opts.len() == 1)
    }

    fn to_board(&self) -> Board {
        let tiles = self
            .tiles
            .iter()
            .map(|(&pos, opts)| {
                assert_eq!(opts.len(), 1);
                let &tile = opts.first().unwrap();
                (pos, tile)
            })
            .collect();
        Board { tiles }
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
    let mut board = parse_input(input);
    board.deduce_tiles();
    let mut abstract_board = board.to_abstract_board();
    let board = abstract_board.fully_deduce_tiles();
    board.calculate_cost()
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
#[ignore = "WIP"]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE1), 662985);
}

#[test]
#[ignore = "WIP"]
fn part2_example3() {
    assert_eq!(part2(INPUT_EXAMPLE3), 2663193);
}

#[test]
#[ignore = "WIP"]
fn part2_full() {
    assert_eq!(part2(INPUT), 1262);
}
