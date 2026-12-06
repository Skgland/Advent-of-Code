use std::collections::{BTreeMap, BTreeSet, btree_map};

use helper::{TASKS, Task};
use linkme::distributed_slice;

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2026/day06.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2026/day06.example1.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2026", "06", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2026", "06", "part2"],
    run: || println!("{}", solve_part2_full()),
    include_in_all: true,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Pos {
    x: isize,
    y: isize,
}

impl Pos {
    fn sub(&mut self, pos: Pos) {
        self.x -= pos.x;
        self.y -= pos.y;
    }

    fn add(&mut self, pos: Pos) {
        self.x += pos.x;
        self.y += pos.y;
    }

    fn mirror_x(&self) -> Self {
        Self {
            x: -self.x,
            y: self.y,
        }
    }

    fn mirror_y(&self) -> Self {
        Self {
            x: self.x,
            y: -self.y,
        }
    }

    fn rotate_90(&self) -> Self {
        Self {
            x: self.y,
            y: -self.x,
        }
    }

    fn rotate_180(&self) -> Self {
        self.mirror_x().mirror_y()
    }
}

struct Mesh {
    nodes: BTreeMap<u16, BTreeSet<u16>>,
}

#[derive(Debug)]
struct Grid {
    size: usize,
    nodes: BTreeMap<Pos, u16>,
}

impl Grid {
    fn new() -> Self {
        Self {
            size: 0,
            nodes: BTreeMap::new(),
        }
    }

    fn normalize(&mut self, [f1, mut f2, mut f3]: [Pos; 3]) {
        // swap the key and value so we can lookup by id and inplace update positions
        let mut nodes: BTreeMap<_, _> = std::mem::take(&mut self.nodes)
            .into_iter()
            .map(|(pos, id)| (id, pos))
            .collect();

        // translate all nodes so that node 1 is at 0,0
        let p1 = nodes[&1];
        for pos in nodes.values_mut() {
            pos.sub(p1);
        }

        // adjust fixpoints to account for shifted origin
        f2.sub(f1);
        f3.sub(f1);

        // rotate node 2 around the origin
        let p2 = nodes[&2];

        let fixf2 = if p2 == f2 {
            |_: &mut Pos| {}
        } else if p2.rotate_90() == f2 {
            |pos: &mut Pos| {
                *pos = pos.rotate_90();
            }
        } else if p2.rotate_180() == f2 {
            |pos: &mut Pos| {
                *pos = pos.rotate_180();
            }
        } else if p2.rotate_180().rotate_90() == f2 {
            |pos: &mut Pos| *pos = pos.rotate_180().rotate_90()
        } else {
            unreachable!()
        };

        for pos in nodes.values_mut() {
            fixf2(pos);
        }

        let p3 = nodes[&3];
        let fixf3 = if p3 == f3 {
            |_: &mut Pos| {}
        } else if p3.mirror_x() == f3 {
            |pos: &mut Pos| {
                *pos = pos.mirror_x();
            }
        } else if p3.mirror_y() == f3 {
            |pos: &mut Pos| {
                *pos = pos.mirror_y();
            }
        } else {
            unreachable!()
        };

        for pos in nodes.values_mut() {
            fixf3(pos);
        }

        for pos in nodes.values_mut() {
            pos.add(f1);
        }

        f2.add(f1);
        f3.add(f1);

        let p1 = nodes[&1];
        let p2 = nodes[&2];
        let p3 = nodes[&3];

        assert_eq!([p1, p2, p3], [f1, f2, f3]);

        self.nodes = nodes.into_iter().map(|(id, pos)| (pos, id)).collect();
    }
}

impl Mesh {
    fn new() -> Self {
        Self {
            nodes: BTreeMap::new(),
        }
    }

    fn add_node(&mut self, (idx, connections): (u16, BTreeSet<u16>)) {
        for &con in &connections {
            self.nodes
                .entry(con)
                .and_modify(|b| {
                    b.insert(idx);
                })
                .or_insert_with(|| BTreeSet::from([idx]));
        }

        match self.nodes.entry(idx) {
            btree_map::Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(connections);
            }
            btree_map::Entry::Occupied(mut occupied_entry) => {
                occupied_entry.get_mut().extend(connections);
            }
        }
    }

    fn to_grid(&self) -> Grid {
        // 1. Find any corner (node with 2 neighbors) assign grid coordinate (0,0)
        // 2. Move along both edges (node with 3) till (inclusive) the next corner assigne (0, 1)..(0,n) along one edge and (1, 0)..(n,0) along the other
        // 3. for i in 1..=n
        // 4.1. for j in 1..=n // along diagonal
        // 4.1.1 find common unvisited neighbor between (i-1, j) and (i, j-1) and assign (i, i)

        let mut grid = Grid::new();

        let start = self.find_corner();

        grid.nodes.insert(Pos { x: 0, y: 0 }, start);

        let [mut n1, mut n2] = self.nodes[&start]
            .iter()
            .copied()
            .collect::<Vec<_>>()
            .try_into()
            .expect("a corner must have exactly two neighbors");

        let mut n = 1;

        loop {
            grid.nodes.insert(Pos { x: 0, y: n }, n1);
            grid.nodes.insert(Pos { x: n, y: 0 }, n2);

            let ic1 = self.is_corner(n1);
            let ic2 = self.is_corner(n2);

            debug_assert_eq!(ic1, ic2);

            if ic1 {
                break;
            }

            n1 = self
                .find_unvisited_neighbor_edge_or_corner(n1, &grid)
                .expect("we break once we have found the next corner");
            n2 = self
                .find_unvisited_neighbor_edge_or_corner(n2, &grid)
                .expect("n1 has another neighbor so so should n2");

            n += 1;
        }

        for x in 1..=n {
            for y in 1..=n {
                let p1 = Pos { x: x - 1, y };
                let p2 = Pos { x, y: y - 1 };
                let Some(node) = self.find_common_unvisited_neighbor(p1, p2, &grid) else {
                    panic!("No common neighbor {p1:?}, {p2:?}");
                };
                grid.nodes.insert(Pos { x, y }, node);
            }
        }

        grid.size = (n + 1) as usize;

        grid
    }

    fn find_corner(&self) -> u16 {
        self.nodes
            .keys()
            .copied()
            .find(|&n| self.is_corner(n))
            .unwrap()
    }

    fn find_unvisited_neighbor_edge_or_corner(&self, n2: u16, grid: &Grid) -> Option<u16> {
        for node in &self.nodes[&n2] {
            if self.nodes[node].len() <= 3 && !grid.nodes.values().any(|n| n == node) {
                return Some(*node);
            }
        }
        None
    }

    fn find_common_unvisited_neighbor(&self, p1: Pos, p2: Pos, grid: &Grid) -> Option<u16> {
        let n1 = grid.nodes[&p1];
        let n2 = grid.nodes[&p2];
        let cons1 = &self.nodes[&n1];
        let cons2 = &self.nodes[&n2];

        cons1
            .intersection(cons2)
            .copied()
            .find(|common| grid.nodes.values().all(|visited| visited != common))
    }

    fn is_corner(&self, n1: u16) -> bool {
        self.nodes[&n1].len() == 2
    }
}

fn parse_node(line: &str) -> (u16, BTreeSet<u16>) {
    let (idx, cons) = line.split_once('-').unwrap();
    let idx = idx.parse().unwrap();
    let cons = cons.split(',').map(|s| s.parse().unwrap()).collect();
    (idx, cons)
}

fn parse_input(input: &str) -> Mesh {
    input
        .lines()
        .map(parse_node)
        .fold(Mesh::new(), |mut acc, node| {
            acc.add_node(node);
            acc
        })
}

pub fn part1(input: &str) -> u16 {
    let grid = parse_input(input).to_grid();

    let middle = grid.size / 2;

    grid.nodes[&Pos {
        x: middle as isize,
        y: middle as isize,
    }]
}

fn part2(input: &str, fixpoints: [Pos; 3], node: u16) -> String {
    let mut grid = parse_input(input).to_grid();
    grid.normalize(fixpoints);
    let pos = grid
        .nodes
        .into_iter()
        .find(|&(_, idx)| idx == node)
        .unwrap()
        .0;
    format!("{},{}", pos.x, pos.y)
}

fn solve_part2_full() -> String {
    const F1: Pos = Pos { x: 47, y: 30 };
    const F2: Pos = Pos { x: 29, y: 59 };
    const F3: Pos = Pos { x: 56, y: 35 };
    part2(INPUT, [F1, F2, F3], 2026)
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), 6);
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), 1487);
}

#[test]
fn part2_example1() {
    const F1: Pos = Pos { x: 11, y: 20 };
    const F2: Pos = Pos { x: 10, y: 22 };
    const F3: Pos = Pos { x: 12, y: 20 };

    assert_eq!(part2(INPUT_EXAMPLE1, [F1, F2, F3], 7), "12,22");
}

#[test]
fn part2_full() {
    assert_eq!(solve_part2_full(), "42,55");
}
