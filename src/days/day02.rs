use crate::solution::Solution;
use anyhow::Result;
use std::cmp::Ordering;

pub struct Day02;

impl Day02 {
    const ORDER: &str = "roygbv";

    fn route_len(positions: impl Iterator<Item = char>) -> usize {
        let mut total = 0;
        let mut current = 'r';
        for p in positions {
            total += Self::distance(current, p);
            current = p;
        }
        total
    }

    fn ordering(a: char, b: char) -> Ordering {
        if a == b {
            return Ordering::Equal;
        }
        if b == 'r' {
            return Ordering::Greater;
        }
        if a == 'r' {
            return Ordering::Less;
        }
        Self::pos(b).cmp(&Self::pos(a))
    }

    fn pos(c: char) -> usize {
        Self::ORDER.find(c).expect("unknown position")
    }

    fn distance(from: char, to: char) -> usize {
        (Self::pos(to) + 5 - Self::pos(from)) % 6 + 1
    }
}

impl Solution for Day02 {
    fn part1(&self, input: &str) -> Result<String> {
        Ok(Self::route_len(input.trim().chars()).to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let mut chars: Vec<char> = input.trim().chars().collect();
        chars.sort_by(|a, b| Day02::ordering(*a, *b));
        Ok(Self::route_len(chars.into_iter()).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works() {
        assert_eq!(Day02.part1("roygbv").unwrap(), "11");
    }

    #[test]
    fn part1_works_2() {
        assert_eq!(Day02.part1("vbgyor").unwrap(), "30");
    }

    #[test]
    fn part1_works_3() {
        assert_eq!(Day02.part1("vvvvvv\n").unwrap(), "35");
    }

    #[test]
    fn part2_works() {
        assert_eq!(Day02.part2("vrvbvg").unwrap(), "33");
    }

    #[test]
    fn part2_works_2() {
        assert_eq!(Day02.part2("groovyyoyo").unwrap(), "55");
    }

    #[test]
    fn part2_works_3() {
        assert_eq!(Day02.part2("roygbvroygbvroygbv\n").unwrap(), "103");
    }
}
