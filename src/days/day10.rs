use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::hash::{BuildHasherDefault, Hasher};

use crate::solution::Solution;
use anyhow::{Context, Result};

pub struct Day10;

struct Grid {
    cells: Vec<char>,
    width: usize,
    height: usize,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let rows: Vec<&str> = input.lines().map(str::trim).collect();
        let height = rows.len();
        let width = rows.first().map_or(0, |row| row.chars().count());
        let cells: Vec<char> = rows.iter().flat_map(|row| row.chars()).collect();
        Self {
            cells,
            width,
            height,
        }
    }

    fn get(&self, row: usize, col: usize) -> Option<char> {
        if row < self.height && col < self.width {
            Some(self.cells[row * self.width + col])
        } else {
            None
        }
    }
}

impl std::ops::Index<usize> for Grid {
    type Output = [char];
    fn index(&self, row: usize) -> &[char] {
        &self.cells[row * self.width..(row + 1) * self.width]
    }
}

impl std::ops::IndexMut<usize> for Grid {
    fn index_mut(&mut self, row: usize) -> &mut [char] {
        &mut self.cells[row * self.width..(row + 1) * self.width]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    UP,
    RIGHT,
    DOWN,
    LEFT,
}

type Coords = (usize, usize);

const ROBOT: char = '@';
const PATH: char = '.';
const CRYSTAL: char = '#';
const SHELTER: char = 'S';

#[derive(Default)]
struct FastHasher(u64);

impl Hasher for FastHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0 ^ byte as u64).wrapping_mul(0x100000001b3);
        }
    }

    fn write_u64(&mut self, mut x: u64) {
        x ^= x >> 30;
        x = x.wrapping_mul(0xbf58476d1ce4e5b9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94d049bb133111eb);
        x ^= x >> 31;
        self.0 = x;
    }
}

type FastMap = HashMap<u64, u32, BuildHasherDefault<FastHasher>>;

struct Automaton {
    bits: u32,
    mask: u64,
    trans: Vec<u16>,
    rev: Vec<Vec<u16>>,
}

impl Day10 {
    // part 1

    fn solve_single_grid(grid: &Grid) -> u64 {
        Self::find_robots(grid)
            .iter()
            .filter_map(|&start| Self::shortest_path(grid, start))
            .map(|length| length as u64)
            .sum::<u64>()
    }

    fn shortest_path(grid: &Grid, start: Coords) -> Option<usize> {
        let mut dist = vec![[u32::MAX; 5]; grid.width * grid.height];
        let mut queue = VecDeque::new();
        let (row, col) = start;
        dist[row * grid.width + col][4] = 0;
        queue.push_back((row, col, None::<Direction>));

        while let Some((row, col, prev)) = queue.pop_front() {
            let distance = dist[row * grid.width + col][Self::direction_index(prev)];
            for direction in Self::potential_dirs(&prev) {
                let Some((next_row, next_col)) = Self::neighbour(row, col, direction) else {
                    continue;
                };
                match grid.get(next_row, next_col) {
                    Some(SHELTER) => return Some(distance as usize + 1),
                    Some(PATH) => {
                        let slot = &mut dist[next_row * grid.width + next_col]
                            [Self::direction_index(Some(*direction))];
                        if *slot == u32::MAX {
                            *slot = distance + 1;
                            queue.push_back((next_row, next_col, Some(*direction)));
                        }
                    }
                    _ => {}
                }
            }
        }
        None
    }

    fn direction_index(direction: Option<Direction>) -> usize {
        match direction {
            None => 4,
            Some(Direction::UP) => 0,
            Some(Direction::RIGHT) => 1,
            Some(Direction::DOWN) => 2,
            Some(Direction::LEFT) => 3,
        }
    }

    fn find_robots(grid: &Grid) -> Vec<Coords> {
        let mut result = vec![];
        for row in 0..grid.height {
            for col in 0..grid.width {
                if grid.get(row, col) == Some(ROBOT) {
                    result.push((row, col));
                }
            }
        }
        result
    }

    fn potential_dirs(prev_dir: &Option<Direction>) -> &'static [Direction] {
        match prev_dir {
            Some(direction) => match direction {
                Direction::UP => &[Direction::UP, Direction::RIGHT, Direction::LEFT],
                Direction::RIGHT => &[Direction::UP, Direction::RIGHT, Direction::DOWN],
                Direction::DOWN => &[Direction::RIGHT, Direction::DOWN, Direction::LEFT],
                Direction::LEFT => &[Direction::UP, Direction::DOWN, Direction::LEFT],
            },
            None => &[
                Direction::UP,
                Direction::RIGHT,
                Direction::DOWN,
                Direction::LEFT,
            ],
        }
    }

    fn neighbour(row: usize, col: usize, direction: &Direction) -> Option<Coords> {
        match direction {
            Direction::UP => row.checked_sub(1).map(|row| (row, col)),
            Direction::RIGHT => Some((row, col + 1)),
            Direction::DOWN => Some((row + 1, col)),
            Direction::LEFT => col.checked_sub(1).map(|col| (row, col)),
        }
    }

    // part 2

    fn minimum_broadcast(grid: &Grid) -> Option<u32> {
        let (component_of, components) = Self::walkable_components(grid);

        let mut shelter_of_component: Vec<Option<Coords>> = vec![None; components.len()];
        for row in 0..grid.height {
            for col in 0..grid.width {
                if grid.get(row, col) == Some(SHELTER) {
                    let component = component_of[row * grid.width + col]?;
                    if shelter_of_component[component]
                        .replace((row, col))
                        .is_some()
                    {
                        return None;
                    }
                }
            }
        }

        let robots = Self::find_robots(grid);
        let mut automata = Vec::with_capacity(robots.len());
        let mut start = 0u64;
        let mut goal = 0u64;
        let mut shift = 0u32;

        for &(robot_row, robot_col) in &robots {
            let component_id = component_of[robot_row * grid.width + robot_col]?;
            let component = &components[component_id];

            let mut index_of = HashMap::with_capacity(component.len());
            for (index, &coords) in component.iter().enumerate() {
                index_of.insert(coords, index as u16);
            }

            let size = component.len();
            let bits = (usize::BITS - (size - 1).leading_zeros()).max(1);
            let mask = if bits >= u64::BITS {
                u64::MAX
            } else {
                (1u64 << bits) - 1
            };

            let shelter = shelter_of_component[component_id]?;
            let start_local = index_of[&(robot_row, robot_col)];
            let goal_local = index_of[&shelter];

            let mut trans = vec![0u16; size * 4];
            for (local, &(row, col)) in component.iter().enumerate() {
                for (direction_index, direction) in [
                    Direction::UP,
                    Direction::RIGHT,
                    Direction::DOWN,
                    Direction::LEFT,
                ]
                .iter()
                .enumerate()
                {
                    let target = match Self::neighbour(row, col, direction) {
                        Some((next_row, next_col))
                            if next_row < grid.height && next_col < grid.width =>
                        {
                            let target = next_row * grid.width + next_col;
                            if component_of[target] == Some(component_id) {
                                index_of[&(next_row, next_col)]
                            } else {
                                local as u16
                            }
                        }
                        _ => local as u16,
                    };
                    trans[local * 4 + direction_index] = target;
                }
            }

            let mut rev = vec![Vec::new(); size * 4];
            for local in 0..size {
                for direction_index in 0..4 {
                    let target = trans[local * 4 + direction_index] as usize;
                    rev[target * 4 + direction_index].push(local as u16);
                }
            }

            automata.push(Automaton {
                bits,
                mask,
                trans,
                rev,
            });
            start |= (start_local as u64) << shift;
            goal |= (goal_local as u64) << shift;
            shift += bits;
        }

        if shift > u64::BITS {
            return None;
        }

        if start == goal {
            return Some(0);
        }

        let mut dist_forward: FastMap = FastMap::default();
        let mut dist_backward: FastMap = FastMap::default();
        dist_forward.insert(start, 0);
        dist_backward.insert(goal, 0);

        let mut frontier_forward = vec![start];
        let mut frontier_backward = vec![goal];
        let mut depth_forward = 0u32;
        let mut depth_backward = 0u32;
        let mut best = u32::MAX;
        let mut predecessors = Vec::new();

        while depth_forward + depth_backward < best {
            if frontier_forward.is_empty() || frontier_backward.is_empty() {
                break;
            }
            if frontier_forward.len() <= frontier_backward.len() {
                depth_forward += 1;
                let mut next = Vec::new();
                for &state in &frontier_forward {
                    for direction in 0..4 {
                        let next_state = Self::apply(&automata, state, direction);
                        if let Entry::Vacant(entry) = dist_forward.entry(next_state) {
                            entry.insert(depth_forward);
                            if let Some(&other) = dist_backward.get(&next_state) {
                                best = best.min(depth_forward + other);
                            }
                            next.push(next_state);
                        }
                    }
                }
                frontier_forward = next;
            } else {
                depth_backward += 1;
                let mut next = Vec::new();
                for &state in &frontier_backward {
                    for direction in 0..4 {
                        Self::predecessors(&automata, state, direction, &mut predecessors);
                        for &previous in &predecessors {
                            if let Entry::Vacant(entry) = dist_backward.entry(previous) {
                                entry.insert(depth_backward);
                                if let Some(&other) = dist_forward.get(&previous) {
                                    best = best.min(depth_backward + other);
                                }
                                next.push(previous);
                            }
                        }
                    }
                }
                frontier_backward = next;
            }
        }

        (best != u32::MAX).then_some(best)
    }

    fn walkable_components(grid: &Grid) -> (Vec<Option<usize>>, Vec<Vec<Coords>>) {
        let mut component_of = vec![None; grid.width * grid.height];
        let mut components: Vec<Vec<Coords>> = Vec::new();

        for row in 0..grid.height {
            for col in 0..grid.width {
                let index = row * grid.width + col;
                if grid.get(row, col) == Some(CRYSTAL) || component_of[index].is_some() {
                    continue;
                }
                let component_id = components.len();
                let mut stack = vec![(row, col)];
                let mut component = Vec::new();
                component_of[index] = Some(component_id);

                while let Some((current_row, current_col)) = stack.pop() {
                    component.push((current_row, current_col));
                    for direction in [
                        Direction::UP,
                        Direction::RIGHT,
                        Direction::DOWN,
                        Direction::LEFT,
                    ] {
                        let Some((next_row, next_col)) =
                            Self::neighbour(current_row, current_col, &direction)
                        else {
                            continue;
                        };
                        if next_row >= grid.height || next_col >= grid.width {
                            continue;
                        }
                        let next_index = next_row * grid.width + next_col;
                        if grid.get(next_row, next_col) != Some(CRYSTAL)
                            && component_of[next_index].is_none()
                        {
                            component_of[next_index] = Some(component_id);
                            stack.push((next_row, next_col));
                        }
                    }
                }
                components.push(component);
            }
        }

        (component_of, components)
    }

    fn apply(automata: &[Automaton], state: u64, direction: usize) -> u64 {
        let mut next = 0u64;
        let mut shift = 0u32;
        for automaton in automata {
            let cell = ((state >> shift) & automaton.mask) as usize;
            next |= (automaton.trans[cell * 4 + direction] as u64) << shift;
            shift += automaton.bits;
        }
        next
    }

    fn predecessors(automata: &[Automaton], state: u64, direction: usize, out: &mut Vec<u64>) {
        fn recurse(
            automata: &[Automaton],
            index: usize,
            shift: u32,
            source: u64,
            built: u64,
            direction: usize,
            out: &mut Vec<u64>,
        ) {
            if index == automata.len() {
                out.push(built);
                return;
            }
            let automaton = &automata[index];
            let cell = ((source >> shift) & automaton.mask) as usize;
            for &previous in &automaton.rev[cell * 4 + direction] {
                recurse(
                    automata,
                    index + 1,
                    shift + automaton.bits,
                    source,
                    built | ((previous as u64) << shift),
                    direction,
                    out,
                );
            }
        }

        out.clear();
        recurse(automata, 0, 0, state, 0, direction, out);
    }
}

impl Solution for Day10 {
    fn part1(&self, input: &str) -> Result<String> {
        let result = input
            .split("\n\n")
            .filter(|part| !part.trim().is_empty())
            .map(|part| {
                let grid = Grid::parse(part);
                Self::solve_single_grid(&grid)
            })
            .fold(1u64, |acc, x| acc * x);

        Ok(result.to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let mut result: u64 = 1;
        for part in input.split("\n\n").filter(|part| !part.trim().is_empty()) {
            let grid = Grid::parse(part);
            let instructions =
                Self::minimum_broadcast(&grid).context("region has no broadcast solution")?;
            result *= instructions as u64;
        }

        Ok(result.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
                    #@#...#@....#@....#
                    #.#.#.#.###.#.#####
                    #...#.#.#.#.#.#...#
                    #.#####.#.#.#.#.#.#
                    #....S#...#S#...#S#
                    ###################

                    #########################
                    #@..#.#@....#@..#.#@....#
                    #.###.#.#####.#.#.#####.#
                    #.....#.#...#.#.#.#.#...#
                    #####.#.#.###.###.#.#.###
                    #....S#....S#....S#....S#
                    #########################

                    #########################
                    #@..#...#@....#.#@......#
                    #.#.#.#.#.#####.#.#.#####
                    #.#...#.#.#.....#.#.....#
                    #.#######.#.###.#.#####.#
                    #...#...#.#...#.#.#...#.#
                    #.#.#.###.###.#.#.###.#.#
                    #.#....S#.....#S#...#..S#
                    #########################";

    #[test]
    fn part1_works() {
        assert_eq!(Day10.part1(EXAMPLE).unwrap(), "48384");
    }

    #[test]
    fn part2_works() {
        assert_eq!(Day10.part2(EXAMPLE).unwrap(), "11424");
    }
}
