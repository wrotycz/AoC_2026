use std::collections::{HashMap, HashSet, VecDeque};

use crate::solution::Solution;
use anyhow::{Result, bail};

pub struct Day06;

impl Day06 {
    fn eccentricity(adj: &HashMap<u64, HashSet<u64>>, start: u64) -> Option<usize> {
        let mut dist: HashMap<u64, usize> = HashMap::new();
        let mut queue = VecDeque::new();
        dist.insert(start, 0);
        queue.push_back(start);

        while let Some(node) = queue.pop_front() {
            let d = dist[&node];
            if let Some(neighbors) = adj.get(&node) {
                for &next in neighbors {
                    if !dist.contains_key(&next) {
                        dist.insert(next, d + 1);
                        queue.push_back(next);
                    }
                }
            }
        }

        if dist.len() == adj.len() {
            dist.values().copied().max()
        } else {
            None
        }
    }

    fn connect(connections: &mut HashMap<u64, HashSet<u64>>, connection: &str) -> Result<()> {
        let (start, ends) = Self::parse_input_line(connection)?;
        for end in ends {
            connections.entry(start).or_default().insert(end);
            connections.entry(end).or_default().insert(start);
        }
        Ok(())
    }

    fn parse_input_line(line: &str) -> Result<(u64, Vec<u64>)> {
        let Some((head, tail)) = line.trim().split_once('-') else {
            bail!("invalid input line: {line:?}")
        };

        let head: u64 = head.parse()?;
        let tail: Vec<u64> = tail
            .split(',')
            .map(|part| part.parse::<u64>())
            .collect::<Result<_, _>>()?;

        Ok((head, tail))
    }
}

impl Solution for Day06 {
    fn part1(&self, input: &str) -> Result<String> {
        let mut connections: HashMap<u64, HashSet<u64>> = HashMap::new();
        for line in input.lines() {
            Self::connect(&mut connections, line)?;
        }
        let mut best: Option<(usize, u64)> = None;
        for &node in connections.keys() {
            let ecc = Self::eccentricity(&connections, node)
                .ok_or_else(|| anyhow::anyhow!("graph is disconnected"))?;
            let better = match best {
                None => true,
                Some((best_ecc, best_node)) => {
                    ecc < best_ecc || (ecc == best_ecc && node < best_node)
                }
            };
            if better {
                best = Some((ecc, node));
            }
        }

        let Some((_, center)) = best else {
            bail!("empty graph");
        };

        Ok(center.to_string())
    }

    fn part2(&self, _input: &str) -> Result<String> {
        bail!("not implemented yet")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_input_line_works() {
        assert_eq!(
            Day06::parse_input_line("5-7,6,2").unwrap(),
            (5, [7, 6, 2].into())
        );
    }

    #[test]
    fn part1_works() {
        assert_eq!(
            Day06
                .part1(
                    "7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3"
                )
                .unwrap(),
            "6"
        );
    }

    // #[test]
    // fn part2_works() {
    //     assert_eq!(Day06.part2(SAMPLE).unwrap(), "35332647");
    // }
}
