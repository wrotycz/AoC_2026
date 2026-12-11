use crate::solution::Solution;
use anyhow::{Result, bail};

pub struct Day11;

type Interval = (i128, i128);

#[derive(Clone, Copy)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

#[derive(Clone, Copy)]
struct Operation {
    operand: i64,
    operator: Op,
}

#[derive(Clone, Copy)]
struct Condition {
    operand: i64,
    operator: Cnd,
}

#[derive(Clone, Copy)]
enum Op {
    AccAdd,
    SubAcc,
}

#[derive(Clone, Copy)]
enum Cnd {
    AccLt,
    AccGt,
}

impl Day11 {
    const ACC_ADD_TOKEN: &str = "acc = acc + ";
    const ACC_EQ_TOKEN: &str = "acc = ";

    fn apply_instruction(acc: i64, instr: Instruction) -> i64 {
        if instr.condition.is_none_or(|cnd| match cnd.operator {
            Cnd::AccLt => acc < cnd.operand,
            Cnd::AccGt => acc > cnd.operand,
        }) {
            match instr.operation.operator {
                Op::AccAdd => return acc + instr.operation.operand,
                Op::SubAcc => return instr.operation.operand - acc,
            }
        } else {
            acc
        }
    }

    fn parse_line(line: &str) -> Result<Instruction> {
        let line = line.trim();
        let Some((op_line, cnd_line)) = line.split_once(" if ") else {
            return Ok(Instruction {
                operation: Self::parse_op(line)?,
                condition: None,
            });
        };
        Ok(Instruction {
            operation: Self::parse_op(op_line)?,
            condition: Some(Self::parse_cnd(cnd_line)?),
        })
    }

    fn parse_op(op_line: &str) -> Result<Operation> {
        if op_line.starts_with(Self::ACC_ADD_TOKEN) {
            let operand_str: String = op_line.chars().skip(Self::ACC_ADD_TOKEN.len()).collect();
            Ok(Operation {
                operand: operand_str.parse()?,
                operator: Op::AccAdd,
            })
        } else {
            let operand_suffixed: String = op_line.chars().skip(Self::ACC_EQ_TOKEN.len()).collect();
            let Some((operand_str, _)) = operand_suffixed.split_once(" - ") else {
                bail!("sub operator not found")
            };
            Ok(Operation {
                operand: operand_str.parse()?,
                operator: Op::SubAcc,
            })
        }
    }

    fn parse_cnd(cnd_line: &str) -> Result<Condition> {
        let Some((_, operand)) = cnd_line.split_once(" < ") else {
            let Some((_, operand)) = cnd_line.split_once(" > ") else {
                bail!("no condition operator found")
            };
            return Ok(Condition {
                operand: operand.parse()?,
                operator: Cnd::AccGt,
            });
        };
        Ok(Condition {
            operand: operand.parse()?,
            operator: Cnd::AccLt,
        })
    }

    fn preimage(intervals: &[Interval], instruction: Instruction) -> Vec<Interval> {
        let operand = i128::from(instruction.operation.operand);
        let mut pieces = Vec::with_capacity(intervals.len() * 2);
        for &(start, end) in intervals {
            let (mapped_start, mapped_end) = match instruction.operation.operator {
                Op::AccAdd => (start - operand, end - operand),
                Op::SubAcc => (operand - end, operand - start),
            };
            let Some(condition) = instruction.condition else {
                pieces.push((mapped_start, mapped_end));
                continue;
            };
            let bound = i128::from(condition.operand);
            let (condition_start, condition_end, complement_start, complement_end) =
                match condition.operator {
                    Cnd::AccLt => (i128::MIN, bound - 1, bound, i128::MAX),
                    Cnd::AccGt => (bound + 1, i128::MAX, i128::MIN, bound),
                };
            let mapped = (
                mapped_start.max(condition_start),
                mapped_end.min(condition_end),
            );
            if mapped.0 <= mapped.1 {
                pieces.push(mapped);
            }
            let unchanged = (start.max(complement_start), end.min(complement_end));
            if unchanged.0 <= unchanged.1 {
                pieces.push(unchanged);
            }
        }
        Self::merge_intervals(pieces)
    }

    fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
        intervals.sort_unstable();
        let mut merged: Vec<Interval> = Vec::with_capacity(intervals.len());
        for (start, end) in intervals {
            match merged.last_mut() {
                Some(last) if start <= last.1.saturating_add(1) => {
                    last.1 = last.1.max(end);
                }
                _ => merged.push((start, end)),
            }
        }
        merged
    }
}

impl Solution for Day11 {
    fn part1(&self, input: &str) -> Result<String> {
        let instructions: Vec<Instruction> =
            input.lines().map(Self::parse_line).collect::<Result<_>>()?;
        let result: i64 = instructions
            .iter()
            .fold(2026, |acc, instr| Self::apply_instruction(acc, *instr));
        Ok(result.to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let instructions: Vec<Instruction> =
            input.lines().map(Self::parse_line).collect::<Result<_>>()?;
        let mut intervals: Vec<Interval> = vec![(2026, 2026)];
        for &instruction in instructions.iter().rev() {
            intervals = Self::preimage(&intervals, instruction);
        }
        let count: i128 = intervals.iter().map(|&(start, end)| end - start + 1).sum();

        Ok(count.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
    acc = 1538 - acc
    acc = 2109 - acc if acc > 1055
    acc = acc + 513
    acc = acc + -8 if acc > 1554
    acc = 3937 - acc
    acc = 4773 - acc if acc > 2385
    acc = acc + 1 if acc > 2380
    acc = 4765 - acc if acc < 2382
    acc = acc + -1 if acc < 2384
    acc = 4769 - acc if acc < 2385
    acc = acc + -359";

    #[test]
    fn part1_works() {
        assert_eq!(Day11.part1(EXAMPLE).unwrap(), "3545");
    }

    #[test]
    fn part2_works() {
        assert_eq!(Day11.part2(EXAMPLE).unwrap(), "40");
    }
}
