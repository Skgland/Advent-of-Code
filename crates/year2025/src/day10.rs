use helper::{TASKS, Task};
use linkme::distributed_slice;
use std::{
    collections::{BTreeMap, BTreeSet},
    num::ParseIntError,
    str::FromStr,
    sync::{Arc, Mutex},
};

const INPUT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/personal/year2025/day10.txt"
));

#[cfg(test)]
const INPUT_EXAMPLE1: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../inputs/example/year2025/day10.example1.txt"
));

#[distributed_slice(TASKS)]
static PART1: Task = Task {
    path: &["2025", "10", "part1"],
    run: || println!("{}", part1(INPUT)),
    include_in_all: true,
};

#[distributed_slice(TASKS)]
static PART2: Task = Task {
    path: &["2025", "10", "part2"],
    run: || println!("{}", part2(INPUT)),
    include_in_all: true,
};

#[derive(Debug)]
struct Machine {
    target: u16,
    buttons: Vec<u16>,
    joltages: Vec<u16>,
}

#[derive(Debug, Clone, Copy)]
struct Range {
    min: u16,
    max: u16,
}

impl Range {
    const MAX: Self = Self {
        min: 0,
        max: u16::MAX,
    };

    fn len(&self) -> u16 {
        self.max - self.min + 1
    }

    fn is_singleton(&self) -> bool {
        self.min == self.max
    }
}

#[derive(Debug, Clone)]
struct ConstraintSystem {
    button_bounds: Vec<Range>,
    constraints: BTreeMap<usize, Vec<Arc<Constraint>>>,
}

impl ConstraintSystem {
    fn add_constraint(&mut self, c: Constraint) -> bool {
        let max_button_idx = c
            .buttons
            .iter()
            .copied()
            .max()
            .expect("a constraint needs at least one button");
        if self.button_bounds.len() <= max_button_idx {
            self.button_bounds.resize(max_button_idx + 1, Range::MAX);
        }

        let c = Arc::new(c);

        for &idx in &c.buttons {
            self.constraints.entry(idx).or_default().push(c.clone())
        }

        let mut todo = BTreeSet::from_iter(c.buttons.clone());
        self.update_bounds(&mut todo)
    }

    // returns false when the added constraints makes the system unsolvable
    fn update_bounds(&mut self, todo: &mut BTreeSet<usize>) -> bool {
        while let Some(idx) = todo.pop_first() {
            for constraint in &self.constraints[&idx] {
                let mut changed = false;

                let other_min_sum: u16 = constraint
                    .buttons
                    .iter()
                    .filter(|&&idx2| idx2 != idx)
                    .map(|idx| self.button_bounds[*idx].min)
                    .sum();
                if other_min_sum > constraint.sum {
                    return false;
                }

                let max = constraint.sum - other_min_sum;
                if self.button_bounds[idx].max > max {
                    self.button_bounds[idx].max = max;
                    changed = true;
                }

                let other_sum_max = constraint
                    .buttons
                    .iter()
                    .filter(|&&idx2| idx2 != idx)
                    .map(|idx| self.button_bounds[*idx].max)
                    .try_fold(0u16, |acc, next| acc.checked_add(next));

                if let Some(osm) = other_sum_max
                    && let Some(max) = osm.checked_add(self.button_bounds[idx].max)
                {
                    if max < constraint.sum {
                        return false;
                    }
                }

                if let Some(osm) = other_sum_max
                    && osm <= constraint.sum
                {
                    let min = constraint.sum - osm;
                    if self.button_bounds[idx].min < min {
                        self.button_bounds[idx].min = min;
                        changed = true
                    }
                }

                if changed {
                    if self.button_bounds[idx].max < self.button_bounds[idx].min {
                        return false;
                    }

                    todo.extend(
                        constraint
                            .buttons
                            .iter()
                            .copied()
                            .filter(|&idx2| idx != idx2),
                    );
                }
            }
        }

        true
    }

    fn new() -> Self {
        Self {
            button_bounds: Vec::new(),
            constraints: BTreeMap::new(),
        }
    }

    fn solve(&self) -> Option<u16> {
        if let Some(min) = self.solution() {
            return Some(min);
        }

        let mut total_min = None;

        let mut todo = vec![self.clone()];
        while let Some(system) = todo.pop() {
            if let Some(total_min) = total_min
                && total_min <= system.min_sum()
            {
                continue;
            }

            let (btn_idx, btn_range) = system
                .button_bounds
                .iter()
                .enumerate()
                .filter(|(_, r)| !r.is_singleton())
                .max_by(|(l_idx, l_range), (r_idx, r_range)| {
                    system.constraints[l_idx]
                        .len()
                        .cmp(&system.constraints[r_idx].len())
                        .then(l_range.len().cmp(&r_range.len()))
                })
                .expect("there must be at least one button");

            let middle = btn_range.min.midpoint(btn_range.max);

            for new_range in [
                Range {
                    min: btn_range.min,
                    max: middle,
                },
                Range {
                    min: middle + 1,
                    max: btn_range.max,
                },
            ] {
                if new_range.min > new_range.max {
                    panic!("invalid range: {new_range:?} {btn_range:?} {middle}");
                }

                let mut new_system = system.clone();
                new_system.button_bounds[btn_idx] = new_range;

                let mut update_todo = system.constraints[&btn_idx]
                    .iter()
                    .flat_map(|c| &c.buttons)
                    .copied()
                    .filter(|&idx| idx != btn_idx)
                    .collect();
                if new_system.update_bounds(&mut update_todo) {
                    if let Some(min) = new_system.solution() {
                        if let Some(total_min) = &mut total_min {
                            if *total_min > min {
                                *total_min = min;
                            }
                        } else {
                            total_min = Some(min);
                        }
                    } else {
                        todo.push(new_system);
                    }
                }
            }
        }

        total_min
    }

    fn min_sum(&self) -> u16 {
        self.constraints
            .values()
            .flatten()
            .map(|c| c.sum)
            .max()
            .expect("we must have at leats one constraint")
    }

    fn combinations(&self) -> u128 {
        self.button_bounds.iter().map(|b| b.len() as u128).product()
    }

    fn solution(&self) -> Option<u16> {
        self.button_bounds.iter().try_fold(0, |acc, next| {
            if next.min != next.max {
                return None;
            }
            Some(acc + next.min)
        })
    }
}

#[derive(Debug)]
struct Constraint {
    buttons: Vec<usize>,
    sum: u16,
}

impl Machine {
    fn min_lamp_pushes(&self) -> u32 {
        let mut min = self.buttons.len() as u32;

        for push_pattern in 1..(2u32.pow(self.buttons.len() as u32)) {
            let buttons_pushed = push_pattern.count_ones();
            if buttons_pushed >= min {
                continue;
            }

            if self.target == self.push_toggle_buttons(push_pattern) {
                min = buttons_pushed;
            }
        }

        min
    }

    fn push_toggle_buttons(&self, push_pattern: u32) -> u16 {
        let mut state = 0;
        for (idx, toggle) in self.buttons.iter().enumerate() {
            if push_pattern & (1 << idx) != 0 {
                state ^= toggle;
            }
        }
        state
    }

    fn as_constraint_system(&self) -> ConstraintSystem {
        let mut system = ConstraintSystem::new();

        for constraint in self.as_constraints() {
            if !system.add_constraint(constraint) {
                panic!("constraints unsolvable");
            }
        }

        system
    }

    fn as_constraints(&self) -> Vec<Constraint> {
        self.joltages
            .iter()
            .copied()
            .enumerate()
            .map(|(lamp_idx, joltage)| {
                let buttons = self
                    .buttons
                    .iter()
                    .enumerate()
                    .filter_map(|(button_idx, button)| {
                        if button & (1 << lamp_idx) != 0 {
                            Some(button_idx)
                        } else {
                            None
                        }
                    })
                    .collect();
                Constraint {
                    buttons,
                    sum: joltage,
                }
            })
            .collect()
    }
}

impl FromStr for Machine {
    type Err = ParseIntError;

    fn from_str(mut s: &str) -> Result<Self, Self::Err> {
        s = s.strip_prefix('[').unwrap();
        s = s.strip_suffix('}').unwrap();

        let (target, s) = s.split_once("] (").unwrap();
        let (buttons, joltage) = s.split_once(") {").unwrap();

        Ok(Machine {
            target: target.chars().enumerate().fold(0, |acc, (idx, c)| {
                if c == '#' { acc | (1 << idx) } else { acc }
            }),
            buttons: buttons
                .split(") (")
                .map(|button| {
                    let lamp_indices = button
                        .split(',')
                        .map(|lamp_idx| lamp_idx.parse::<u16>())
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(lamp_indices
                        .into_iter()
                        .fold(0, |acc, idx| acc | (1 << idx)))
                })
                .collect::<Result<Vec<_>, _>>()?,
            joltages: joltage
                .split(',')
                .map(|part| part.parse())
                .collect::<Result<Vec<_>, _>>()?,
        })
    }
}

fn parse_input(input: &str) -> impl Iterator<Item = Machine> + '_ {
    input.lines().map(|line| line.parse().unwrap())
}

pub fn part1(input: &str) -> u32 {
    parse_input(input)
        .map(|machine| machine.min_lamp_pushes())
        .sum()
}

pub fn part2(input: &str) -> u16 {
    let machines = parse_input(input).collect::<Vec<_>>();
    let mut sum = 0;
    let mut remaining = machines.len();
    let mutex = Mutex::new((&mut sum, &mut remaining));

    std::thread::scope(|scope| {
        let mutex = &mutex;
        for (idx, machine) in parse_input(input).enumerate() {
            scope.spawn(move || {
                let constraint_system = machine.as_constraint_system();
                let combinations = constraint_system.combinations();

                let pushes = constraint_system.solve().expect("a solution should exist");
                let mut guard = mutex.lock().unwrap();
                *guard.0 += pushes;
                *guard.1 -= 1;

                println!(
                    "Machine {idx:3} ({combinations}): {pushes}, remaining: {}",
                    guard.1
                );
            });
        }
    });
    sum
}

#[test]
fn part1_example1() {
    assert_eq!(part1(INPUT_EXAMPLE1), 2 + 3 + 2);
}

#[test]
fn part1_full() {
    assert_eq!(part1(INPUT), 466);
}

#[test]
fn part2_example1() {
    assert_eq!(part2(INPUT_EXAMPLE1), 10 + 12 + 11);
}

#[test]
#[ignore = "too slow"]
fn part2_full() {
    assert_eq!(part2(INPUT), 17214);
}
