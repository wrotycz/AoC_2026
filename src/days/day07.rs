use crate::solution::Solution;
use anyhow::{Result, bail};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    str::FromStr,
};

pub struct Day07;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Coord {
    instr: Instruction,
    deps: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Exact(i64, i64),
    Relative(i64, i64),
    Between,
}

impl FromStr for Coord {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(without_at) = s.strip_prefix("at") {
            let Some((a, b)) = without_at.trim().split_once(',') else {
                return Err(ParseError::MissingColon);
            };
            Ok(Coord {
                instr: Instruction::Exact(a.parse()?, b.parse()?),
                deps: Vec::new(),
            })
        } else if s.starts_with('-') || s.starts_with('+') {
            let Some((numbers, dependency)) = s.split_once(" from ") else {
                return Err(ParseError::MissingFrom);
            };
            let Some((a, b)) = numbers.split_once(',') else {
                return Err(ParseError::MissingColon);
            };
            Ok(Coord {
                instr: Instruction::Relative(a.parse()?, b.parse()?),
                deps: vec![dependency.trim().to_owned()],
            })
        } else if let Some(rest) = s.strip_prefix("between") {
            let Some((a, b)) = rest.trim().split_once(" and ") else {
                return Err(ParseError::MissingAnd);
            };
            Ok(Coord {
                instr: Instruction::Between,
                deps: vec![a.to_owned(), b.to_owned()],
            })
        } else {
            Err(ParseError::InvalidInput)
        }
    }
}

#[derive(Debug)]
enum ParseError {
    MissingColon,
    MissingFrom,
    MissingAnd,
    InvalidInput,
    BadNumber(std::num::ParseIntError),
}

impl From<std::num::ParseIntError> for ParseError {
    fn from(e: std::num::ParseIntError) -> Self {
        ParseError::BadNumber(e)
    }
}
//
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::MissingColon => write!(f, "expected ','"),
            ParseError::MissingFrom => write!(f, "expected 'from'"),
            ParseError::MissingAnd => write!(f, "expected 'and'"),
            ParseError::InvalidInput => write!(f, "input is invalid"),
            ParseError::BadNumber(e) => write!(f, "bad number: {e}"),
        }
    }
}

impl std::error::Error for ParseError {}

struct Equation {
    terms: Vec<(usize, i64)>,
    rhs_x: i64,
    rhs_y: i64,
}

// Moduli larger than twice any coordinate in the puzzle, so a determined
// modular value can be mapped back to a small signed i64.
const MODULI: [u64; 2] = [1_000_000_007, 998_244_353];

fn mul_mod(a: u64, b: u64, modulo: u64) -> u64 {
    (a as u128 * b as u128 % modulo as u128) as u64
}

fn pow_mod(mut base: u64, mut exponent: u64, modulo: u64) -> u64 {
    let mut result = 1;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = mul_mod(result, base, modulo);
        }
        base = mul_mod(base, base, modulo);
        exponent >>= 1;
    }
    result
}

fn to_mod(value: i64, modulo: u64) -> u64 {
    value.rem_euclid(modulo as i64) as u64
}

fn from_mod(value: u64, modulo: u64) -> i64 {
    if value > modulo / 2 {
        value as i64 - modulo as i64
    } else {
        value as i64
    }
}

/// Solves the linear system modulo `modulo` and returns the target's value
/// if the equations pin it down uniquely.
fn solve_mod(
    equations: &[Equation],
    variables: usize,
    target: usize,
    modulo: u64,
) -> Result<(i64, i64)> {
    let mut rows: Vec<Vec<u64>> = Vec::with_capacity(equations.len());
    for equation in equations {
        let mut row = vec![0; variables + 2];
        for &(variable, coefficient) in &equation.terms {
            row[variable] = (row[variable] + to_mod(coefficient, modulo)) % modulo;
        }
        row[variables] = to_mod(equation.rhs_x, modulo);
        row[variables + 1] = to_mod(equation.rhs_y, modulo);
        rows.push(row);
    }

    let row_count = rows.len();
    let mut pivot_columns = Vec::new();
    let mut pivot_row = 0;
    for column in 0..variables {
        if pivot_row == row_count {
            break;
        }
        let Some(selected) = (pivot_row..row_count).find(|&row| rows[row][column] != 0) else {
            continue;
        };
        rows.swap(pivot_row, selected);

        let inverse = pow_mod(rows[pivot_row][column], modulo - 2, modulo);
        for cell in &mut rows[pivot_row][column..variables + 2] {
            *cell = mul_mod(*cell, inverse, modulo);
        }

        for row in 0..row_count {
            let factor = rows[row][column];
            if row == pivot_row || factor == 0 {
                continue;
            }
            for c in column..variables + 2 {
                let subtract = mul_mod(factor, rows[pivot_row][c], modulo);
                rows[row][c] = (rows[row][c] + modulo - subtract) % modulo;
            }
        }

        pivot_columns.push(column);
        pivot_row += 1;
    }

    for row in &rows {
        if row[..variables].iter().all(|&value| value == 0)
            && (row[variables] != 0 || row[variables + 1] != 0)
        {
            bail!("inconsistent linear system");
        }
    }

    let Some(pivot) = pivot_columns.iter().position(|&column| column == target) else {
        bail!("target is not uniquely determined (free variable)");
    };
    if (0..variables).any(|column| column != target && rows[pivot][column] != 0) {
        bail!("target is not uniquely determined (depends on free variables)");
    }

    Ok((
        from_mod(rows[pivot][variables], modulo),
        from_mod(rows[pivot][variables + 1], modulo),
    ))
}

fn solve_two_moduli(equations: &[Equation], variables: usize, target: usize) -> Result<(i64, i64)> {
    let solution = solve_mod(equations, variables, target, MODULI[0])?;
    for &modulo in &MODULI[1..] {
        if solve_mod(equations, variables, target, modulo)? != solution {
            bail!("modular solutions disagree");
        }
    }
    Ok(solution)
}

impl Day07 {
    fn coords_for(input: &str, target: &str) -> Result<String> {
        let input = Self::parse_input(input)?;
        let mut register: HashMap<&str, (i64, i64)> = HashMap::new();

        let Some((&name, coord)) = input.get_key_value(target) else {
            bail!("missing target in the input");
        };
        let mut queue: VecDeque<(&str, &Coord)> = VecDeque::new();
        queue.push_back((name, coord));

        while let Some((id, coord)) = queue.pop_front() {
            let missing: Vec<&str> = coord
                .deps
                .iter()
                .map(String::as_str)
                .filter(|dep| !register.contains_key(*dep))
                .collect();

            if missing.is_empty() {
                let value = match coord.instr {
                    Instruction::Exact(x, y) => (x, y),
                    Instruction::Relative(dx, dy) => {
                        let (x, y) = register[coord.deps[0].as_str()];
                        (x + dx, y + dy)
                    }
                    Instruction::Between => {
                        let (ax, ay) = register[coord.deps[0].as_str()];
                        let (bx, by) = register[coord.deps[1].as_str()];
                        ((ax + bx) / 2, (ay + by) / 2)
                    }
                };
                register.insert(id, value);
            } else {
                queue.push_back((id, coord));
                for dep in missing.into_iter().rev() {
                    let Some(dep_coord) = input.get(dep) else {
                        bail!("missing definition for {dep}");
                    };
                    queue.push_front((dep, dep_coord));
                }
            }
        }

        let Some((target_x, target_y)) = register.get(target) else {
            bail!("missing target coords");
        };
        Ok(format!("{target_x},{target_y}"))
    }

    fn solve_target(input: &str, target: &str) -> Result<String> {
        let mut parsed: Vec<(&str, Coord)> = Vec::new();
        for line in input.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let Some((name, value)) = line.split_once(" is ") else {
                bail!("line missing `is`: {line}");
            };
            let coord: Coord = value.parse()?;
            parsed.push((name, coord));
        }

        let mut adjacency: HashMap<&str, Vec<&str>> = HashMap::new();
        for (name, coord) in &parsed {
            let name = *name;
            adjacency.entry(name).or_default();
            for dependency in &coord.deps {
                let dependency = dependency.as_str();
                adjacency.entry(dependency).or_default();
                adjacency.get_mut(name).unwrap().push(dependency);
                adjacency.get_mut(dependency).unwrap().push(name);
            }
        }

        if !adjacency.contains_key(target) {
            bail!("missing target {target}");
        }

        let mut component: HashSet<&str> = HashSet::new();
        let mut stack = vec![target];
        while let Some(name) = stack.pop() {
            if !component.insert(name) {
                continue;
            }
            if let Some(neighbours) = adjacency.get(name) {
                stack.extend(neighbours.iter().copied());
            }
        }

        let mut names: Vec<&str> = component.iter().copied().collect();
        names.sort_unstable();
        let index: HashMap<&str, usize> = names
            .iter()
            .enumerate()
            .map(|(index, &name)| (name, index))
            .collect();

        let mut equations = Vec::new();
        for (name, coord) in &parsed {
            let name = *name;
            if !component.contains(name) {
                continue;
            }
            let lhs = index[name];
            let equation = match coord.instr {
                Instruction::Exact(x, y) => Equation {
                    terms: vec![(lhs, 1)],
                    rhs_x: x,
                    rhs_y: y,
                },
                Instruction::Relative(dx, dy) => Equation {
                    terms: vec![(lhs, 1), (index[coord.deps[0].as_str()], -1)],
                    rhs_x: dx,
                    rhs_y: dy,
                },
                Instruction::Between => Equation {
                    terms: vec![
                        (lhs, 2),
                        (index[coord.deps[0].as_str()], -1),
                        (index[coord.deps[1].as_str()], -1),
                    ],
                    rhs_x: 0,
                    rhs_y: 0,
                },
            };
            equations.push(equation);
        }

        let Some(&target_index) = index.get(target) else {
            bail!("missing target {target}");
        };
        let (x, y) = solve_two_moduli(&equations, names.len(), target_index)?;
        Ok(format!("{x},{y}"))
    }

    fn parse_input(input: &str) -> Result<HashMap<&str, Coord>> {
        let mut result: HashMap<&str, Coord> = HashMap::new();
        for line in input.lines() {
            let Some((key, value_str)) = line.trim().split_once(" is ") else {
                bail!("line missing `is`");
            };
            let coord: Coord = value_str.parse()?;
            result.insert(key, coord);
        }
        Ok(result)
    }
}

impl Solution for Day07 {
    fn part1(&self, input: &str) -> Result<String> {
        Self::coords_for(input, "SHOVEL")
    }

    fn part2(&self, input: &str) -> Result<String> {
        Self::solve_target(input, "X")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_input_works() {
        assert_eq!(
            Day07::parse_input(
                "A is at 10606,13707
            B is +17,-161 from A
            SHOVEL is between F and C"
            )
            .unwrap(),
            [
                (
                    "A",
                    Coord {
                        instr: Instruction::Exact(10606, 13707),
                        deps: [].to_vec()
                    }
                ),
                (
                    "B",
                    Coord {
                        instr: Instruction::Relative(17, -161),
                        deps: ["A".to_string()].to_vec()
                    }
                ),
                (
                    "SHOVEL",
                    Coord {
                        instr: Instruction::Between,
                        deps: ["F".to_string(), "C".to_string()].to_vec()
                    }
                )
            ]
            .into()
        )
    }

    #[test]
    fn parsing_exact_coord_works() {
        assert_eq!(
            "at 10606,13707".parse::<Coord>().unwrap(),
            Coord {
                instr: Instruction::Exact(10606, 13707),
                deps: [].to_vec()
            }
        )
    }

    #[test]
    fn parsing_relative_coord_works() {
        assert_eq!(
            "+17,-161 from A".parse::<Coord>().unwrap(),
            Coord {
                instr: Instruction::Relative(17, -161),
                deps: ["A".to_string()].to_vec()
            }
        )
    }

    #[test]
    fn parsing_between_coord_works() {
        assert_eq!(
            "between F and C".parse::<Coord>().unwrap(),
            Coord {
                instr: Instruction::Between,
                deps: ["F".to_string(), "C".to_string()].to_vec()
            }
        )
    }

    #[test]
    fn part1_works() {
        assert_eq!(
            Day07
                .part1(
                    "A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B"
                )
                .unwrap(),
            "10185,13797"
        );
    }

    #[test]
    fn part2_resolves_undefined_dependencies() {
        // V has no definition of its own; it is pinned down by the two
        // "between" statements, and W has two consistent definitions.
        let input = "A is at 0,0
B is at 10,0
W is at 15,0
X is between A and V
W is between V and B";
        assert_eq!(Day07.part2(input).unwrap(), "10,0");
    }
}
