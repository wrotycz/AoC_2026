use crate::solution::Solution;
use anyhow::Result;
use std::{collections::HashSet, str::FromStr};

pub struct Day05;

const PART1_PRESSES: usize = 3;
const PART2_MAX_DIGITS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Substitute(u64, u64),
    Octagonize,
    Remove,
}

impl FromStr for Instruction {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("->") {
            let (a, b) = get_numbers(s, "->")?;
            Ok(Self::Substitute(a, b))
        } else if s.contains('*') {
            Ok(Self::Multiply(get_single_number(s)?))
        } else if s.contains('/') {
            Ok(Self::Divide(get_single_number(s)?))
        } else {
            match s.trim() {
                "[oct]" => Ok(Self::Octagonize),
                "[bksp]" => Ok(Self::Remove),
                _ => Ok(Self::Append(get_single_number(s)?)),
            }
        }
    }
}

#[derive(Debug)]
enum ParseError {
    NoNumber,
    WrongNumberOfArgs,
    BadNumber(std::num::ParseIntError),
    NotADigit(u64),
}

impl From<std::num::ParseIntError> for ParseError {
    fn from(e: std::num::ParseIntError) -> Self {
        ParseError::BadNumber(e)
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::NoNumber => write!(f, "no number"),
            ParseError::WrongNumberOfArgs => write!(f, "wrong number of arguments"),
            ParseError::BadNumber(e) => write!(f, "bad number: {e}"),
            ParseError::NotADigit(n) => write!(f, "not a digit: {n}"),
        }
    }
}

impl std::error::Error for ParseError {}

fn get_single_number(from: &str) -> Result<u64, ParseError> {
    let digits: String = from.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Err(ParseError::NoNumber);
    }
    Ok(digits.parse()?)
}

fn get_numbers(from: &str, delimiter: &str) -> Result<(u64, u64), ParseError> {
    let mut parts = from.split(delimiter);
    match (parts.next(), parts.next(), parts.next()) {
        (Some(a), Some(b), None) => Ok((get_single_number(a)?, get_single_number(b)?)),
        _ => Err(ParseError::WrongNumberOfArgs),
    }
}

fn digit(n: u64) -> Result<char, ParseError> {
    u32::try_from(n)
        .ok()
        .and_then(|small| char::from_digit(small, 10))
        .ok_or(ParseError::NotADigit(n))
}

impl Day05 {
    /// Returns every value reachable from `"0"`, treating any operation whose
    /// result is longer than `max_digits` as a no-op.
    fn explore(
        instructions: &[Instruction],
        max_digits: usize,
    ) -> Result<HashSet<u64>, ParseError> {
        let mut seen: HashSet<u64> = HashSet::from([0]);
        let mut stack: Vec<String> = vec!["0".to_owned()];

        while let Some(acc) = stack.pop() {
            for instr in instructions {
                let next = Self::op(&acc, instr)?;
                if next.len() > max_digits {
                    continue; // no-op: the state is unchanged and already seen
                }
                if seen.insert(next.parse()?) {
                    stack.push(next);
                }
            }
        }

        Ok(seen)
    }

    /// Inserts every value reachable by applying up to `depth` instructions.
    fn collect_values(
        instructions: &[Instruction],
        acc: &str,
        depth: usize,
        all_values: &mut HashSet<u64>,
    ) -> Result<(), ParseError> {
        if depth == 0 {
            return Ok(());
        }

        for instr in instructions {
            let next = Self::op(acc, instr)?;
            all_values.insert(next.parse::<u64>()?);
            Self::collect_values(instructions, &next, depth - 1, all_values)?;
        }

        Ok(())
    }

    fn parse_input(input: &str) -> Result<Vec<Instruction>, ParseError> {
        input
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
    }

    /// Applies a single instruction to `operand` and normalizes the result.
    fn op(operand: &str, operator: &Instruction) -> Result<String, ParseError> {
        let result: String = match operator {
            Instruction::Append(a) => format!("{operand}{a}"),
            Instruction::Multiply(a) => {
                let value: u64 = operand.parse()?;
                (value * *a).to_string()
            }
            Instruction::Divide(a) => {
                let value: u64 = operand.parse()?;
                (value / *a).to_string()
            }
            Instruction::Substitute(a, b) => {
                let from = digit(*a)?;
                let to = digit(*b)?;

                operand
                    .chars()
                    .map(|c| if c == from { to } else { c })
                    .collect()
            }
            Instruction::Octagonize => {
                let value: u64 = operand.parse()?;
                format!("{value:o}")
            }
            Instruction::Remove => {
                let mut s = operand.to_owned();
                s.pop();
                s
            }
        };
        Ok(Self::normalize(result))
    }

    /// Strips leading zeros; an all-zero string becomes `"0"`.
    fn normalize(mut s: String) -> String {
        let zeros = s.len() - s.trim_start_matches('0').len();
        s.replace_range(..zeros, "");
        if s.is_empty() {
            s.push('0');
        }
        s
    }
}

impl Solution for Day05 {
    fn part1(&self, input: &str) -> Result<String> {
        let instructions = Self::parse_input(input)?;
        let mut all_values: HashSet<u64> = HashSet::from([0]);

        Self::collect_values(&instructions, "0", PART1_PRESSES, &mut all_values)?;

        Ok(all_values.iter().sum::<u64>().to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let instructions = Self::parse_input(input)?;
        let values = Self::explore(&instructions, PART2_MAX_DIGITS)?;

        Ok(values.iter().sum::<u64>().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn instruction_parsing_works() {
        let instructions: Vec<Instruction> = SAMPLE
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            instructions,
            [
                Instruction::Append(9),
                Instruction::Multiply(9),
                Instruction::Divide(2),
                Instruction::Substitute(1, 9),
                Instruction::Octagonize,
                Instruction::Remove
            ]
        );
    }

    #[test]
    fn op_append_works() {
        assert_eq!(Day05::op("0", &Instruction::Append(3)).unwrap(), "3");
    }

    #[test]
    fn op_append_works_2() {
        assert_eq!(Day05::op("3", &Instruction::Append(3)).unwrap(), "33");
    }

    #[test]
    fn op_multiply_works() {
        assert_eq!(Day05::op("0", &Instruction::Multiply(11)).unwrap(), "0");
    }

    #[test]
    fn op_multiply_works_2() {
        assert_eq!(
            Day05::op("123", &Instruction::Multiply(11)).unwrap(),
            "1353"
        );
    }

    #[test]
    fn op_divide_works() {
        assert_eq!(Day05::op("118", &Instruction::Divide(7)).unwrap(), "16");
    }

    #[test]
    fn op_divide_works_2() {
        assert_eq!(Day05::op("16", &Instruction::Divide(7)).unwrap(), "2");
    }

    #[test]
    fn op_substitute_works() {
        assert_eq!(
            Day05::op("101", &Instruction::Substitute(1, 8)).unwrap(),
            "808"
        );
    }

    #[test]
    fn op_substitute_works_2() {
        assert_eq!(Day05::op("0", &Instruction::Substitute(0, 8)).unwrap(), "8");
    }

    #[test]
    fn op_octagonize_works() {
        assert_eq!(Day05::op("123", &Instruction::Octagonize).unwrap(), "173");
    }

    #[test]
    fn op_octagonize_works_2() {
        assert_eq!(Day05::op("173", &Instruction::Octagonize).unwrap(), "255");
    }

    #[test]
    fn op_remove_works() {
        assert_eq!(Day05::op("26", &Instruction::Remove).unwrap(), "2");
    }

    #[test]
    fn op_remove_works_2() {
        assert_eq!(Day05::op("2", &Instruction::Remove).unwrap(), "0");
    }

    #[test]
    fn part1_works() {
        assert_eq!(Day05.part1(SAMPLE).unwrap(), "4268");
    }

    #[test]
    fn part2_works() {
        assert_eq!(Day05.part2(SAMPLE).unwrap(), "35332647");
    }
}
