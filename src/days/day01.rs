use crate::solution::Solution;
use anyhow::Result;
use std::cmp::Reverse;
use std::collections::HashMap;

pub struct Day01;

impl Day01 {
    fn value_counts(input: &str) -> Result<HashMap<u64, u64>> {
        let mut counts = HashMap::new();
        for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
            *counts.entry(line.parse::<u64>()?).or_default() += 1;
        }
        Ok(counts)
    }

    fn multiply_top3(vector: &[(u64, u64)]) -> u64 {
        vector.iter().take(3).map(|&(value, _)| value).product()
    }
}

impl Solution for Day01 {
    fn part1(&self, input: &str) -> Result<String> {
        let mut sorted: Vec<_> = Day01::value_counts(input)?.into_iter().collect();
        sorted.sort_by_key(|&(value, count)| (Reverse(count), value));

        Ok(Day01::multiply_top3(&sorted).to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let mut sorted: Vec<_> = Day01::value_counts(input)?.into_iter().collect();
        sorted.sort_by_key(|&(value, count)| (count, value));

        Ok(Day01::multiply_top3(&sorted).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";

    #[test]
    fn part1_works() {
        assert_eq!(Day01.part1(INPUT).unwrap(), "186276");
    }

    #[test]
    fn part2_works() {
        assert_eq!(Day01.part2(INPUT).unwrap(), "193050");
    }
}
