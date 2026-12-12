use linkme::distributed_slice;
use std::{
    collections::BTreeSet,
    ops::{Div, Mul, Neg, Not, Rem, Sub},
};

pub mod iter;
pub mod md5;

pub struct Task {
    pub path: &'static [&'static str],
    pub run: fn(),
    pub include_in_all: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct UnorderedPair<T>(pub [T; 2]);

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
pub struct Position<T, const DIM: usize> {
    pub coords: [T; DIM],
}

impl Position<isize, 2> {
    pub fn apply(self, dir: Direction) -> Self {
        match dir {
            Direction::North => Position {
                coords: [self.coords[0], self.coords[1] - 1],
            },
            Direction::East => Position {
                coords: [self.coords[0] + 1, self.coords[1]],
            },
            Direction::South => Position {
                coords: [self.coords[0], self.coords[1] + 1],
            },
            Direction::West => Position {
                coords: [self.coords[0] - 1, self.coords[1]],
            },
        }
    }
}

impl<const N: usize> Position<isize, N> {
    pub fn middle(self, other: Self) -> Self {
        let coords = std::array::from_fn(|idx| self.coords[idx].midpoint(other.coords[idx]));
        Self { coords }
    }
}

impl<T: std::ops::Add<Output = T> + Copy, const N: usize> std::ops::Add for Position<T, N> {
    type Output = Position<T, N>;

    fn add(self, rhs: Self) -> Self::Output {
        let mut coords = self.coords;
        for i in 0..N {
            coords[i] = coords[i] + rhs.coords[i];
        }
        Self { coords }
    }
}

impl<T: std::ops::Sub<Output = T> + Copy, const N: usize> std::ops::Sub for Position<T, N> {
    type Output = Position<T, N>;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut coords = self.coords;
        for i in 0..N {
            coords[i] = coords[i] - rhs.coords[i];
        }
        Self { coords }
    }
}

impl<T: std::ops::Neg<Output = T>, const N: usize> std::ops::Neg for Position<T, N> {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            coords: self.coords.map(|i| -i),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

#[allow(non_upper_case_globals)]
impl Direction {
    pub const Up: Self = Self::North;
    pub const Right: Self = Self::East;
    pub const Down: Self = Self::South;
    pub const Left: Self = Self::West;

    pub const EACH: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];
}

impl Neg for Direction {
    type Output = Self;

    fn neg(self) -> Self::Output {
        -(&self)
    }
}

impl Neg for &Direction {
    type Output = Direction;

    fn neg(self) -> Self::Output {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }
}

#[distributed_slice]
pub static TASKS: [Task];

pub fn list_with_prefix<S: AsRef<str>>(prefix: &[S]) {
    if prefix.is_empty() {
        println!("Available tasks: ");
    } else {
        println!(
            "All tasks begining with: {}",
            prefix
                .iter()
                .map(|s| s.as_ref())
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
    for task in tasks_filtered_by_prefix(prefix) {
        println!("\t{}", task.path.join(" "));
    }
}

pub fn tasks_filtered_by_prefix<S: AsRef<str>>(
    prefix: &[S],
) -> impl Iterator<Item = &'static Task> + '_ {
    TASKS.iter().filter(move |task| {
        prefix.len() <= task.path.len()
            && task
                .path
                .iter()
                .zip(prefix)
                .all(|(task, prefix)| *task == prefix.as_ref())
    })
}

pub fn run_all_prefix<S: AsRef<str>>(prefix: &[S]) {
    for task in tasks_filtered_by_prefix(prefix) {
        if task.include_in_all {
            println!("Running {}", task.path.join(" "));
            (task.run)()
        } else {
            println!("Skipping {}", task.path.join(" "))
        }
    }
}

pub trait Zero {
    const ZERO: Self;
}

macro_rules! impl_zero {
    ($($t:ty),+) => {
        $(
            impl Zero for $t {
                const ZERO: Self = 0;
            }
        )*
    };
}

impl_zero!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

pub trait IntegerExtension {
    fn next_power_of_ten(&self) -> Self;
    fn length_base10(&self) -> u32;
}

impl IntegerExtension for u64 {
    fn next_power_of_ten(&self) -> Self {
        match self {
            1..10 => 10,
            10..100 => 100,
            100..1000 => 1000,
            1000..10_000 => 10_000,
            _ => 10u64.pow(self.length_base10()),
        }
    }

    fn length_base10(&self) -> u32 {
        match self {
            1..10 => 1,
            10..100 => 2,
            100..1000 => 3,
            1000..10_000 => 4,
            _ => self.ilog10() + 1,
        }
    }
}

impl IntegerExtension for usize {
    fn next_power_of_ten(&self) -> Self {
        match self {
            1..10 => 10,
            10..100 => 100,
            100..1000 => 1000,
            1000..10_000 => 10_000,
            _ => 10usize.pow(self.ilog10() + 1),
        }
    }

    fn length_base10(&self) -> u32 {
        match self {
            1..10 => 1,
            10..100 => 2,
            100..1000 => 3,
            1000..10_000 => 4,
            _ => self.ilog10() + 1,
        }
    }
}

pub fn lcm<T>(a: T, b: T) -> T
where
    T: Copy + Ord + Rem<Output = T> + Div<Output = T> + Zero + Mul<Output = T>,
{
    a / gcd(a, b) * b
}

pub fn gcd<T>(width: T, height: T) -> T
where
    T: Copy + Ord + Rem<Output = T> + Zero,
{
    let mut a = width;
    let mut b = height;
    if b > a {
        std::mem::swap(&mut a, &mut b);
    }
    while b != Zero::ZERO {
        (a, b) = (b, a % b);
    }
    a
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InPoligon {
    In,
    Out,
    OnEdge,
}

impl InPoligon {
    #[allow(non_upper_case_globals)]
    const Cross: Self = InPoligon::In;
    #[allow(non_upper_case_globals)]
    const NoCross: Self = InPoligon::Out;
}

impl Mul for InPoligon {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (InPoligon::OnEdge, _) | (_, InPoligon::OnEdge) => InPoligon::OnEdge,
            (current, InPoligon::Cross) => !current,
            (current, InPoligon::NoCross) => current,
        }
    }
}

impl Not for InPoligon {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            InPoligon::In => InPoligon::Out,
            InPoligon::Out => InPoligon::In,
            InPoligon::OnEdge => InPoligon::OnEdge,
        }
    }
}

pub fn point_in_polygon<T>(point: [T; 2], polygon: &[[T; 2]]) -> InPoligon
where
    T: PartialOrd + Copy + Zero + Sub<Output = T> + Mul<Output = T>,
{
    // based on the pseudo code from https://de.wikipedia.org/wiki/Punkt-in-Polygon-Test_nach_Jordan 2025-12-09

    let mut state = InPoligon::Out;

    for i in 0..polygon.len() {
        state = state * cross_product_test(point, polygon[i], polygon[(i + 1) % polygon.len()]);
        if state == InPoligon::OnEdge {
            return InPoligon::OnEdge;
        }
    }

    state
}

fn cross_product_test<T>(
    [a_x, a_y]: [T; 2],
    [b_x, mut b_y]: [T; 2],
    [c_x, mut c_y]: [T; 2],
) -> InPoligon
where
    T: PartialOrd + Copy + Zero + Sub<Output = T> + Mul<Output = T>,
{
    if a_y == b_y && b_y == c_y {
        // horizontal line segment
        if (b_x..=c_x).contains(&a_x) || (c_x..=b_x).contains(&a_x) {
            // point on the line segment
            InPoligon::OnEdge
        } else {
            InPoligon::NoCross
        }
    } else if a_y == b_y && a_x == b_x {
        // a is b
        InPoligon::OnEdge
    } else {
        if b_y > c_y {
            std::mem::swap(&mut b_y, &mut c_y);
        }

        if a_y <= b_y || a_y > c_y {
            InPoligon::NoCross
        } else {
            let delta = (b_x - a_x) * (c_y - a_y) - (b_y - a_y) * (c_x - a_x);

            match delta.partial_cmp(&T::ZERO).unwrap() {
                std::cmp::Ordering::Greater => InPoligon::Cross,
                std::cmp::Ordering::Less => InPoligon::NoCross,
                std::cmp::Ordering::Equal => InPoligon::OnEdge,
            }
        }
    }
}
