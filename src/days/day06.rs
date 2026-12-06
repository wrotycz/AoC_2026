use std::collections::{HashMap, HashSet, VecDeque};

use crate::solution::Solution;
use anyhow::{Result, bail};

type Connections = HashMap<u64, HashSet<u64>>;
type Coord = (i64, i64);

const D4: [[[i64; 2]; 2]; 8] = [
    [[1, 0], [0, 1]],   // 0°
    [[0, -1], [1, 0]],  // 90°
    [[-1, 0], [0, -1]], // 180°
    [[0, 1], [-1, 0]],  // 270°
    [[1, 0], [0, -1]],  // reflection across the X axis
    [[-1, 0], [0, 1]],  // reflection across the Y axis
    [[0, 1], [1, 0]],   // reflection across the main diagonal
    [[0, -1], [-1, 0]], // reflection across the anti-diagonal
];

pub struct Day06;

impl Day06 {
    fn distances(connections: &Connections, start: u64) -> HashMap<u64, usize> {
        let mut dist = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);

        while let Some(node) = queue.pop_front() {
            let d = dist[&node];
            if let Some(neighbors) = connections.get(&node) {
                for &next in neighbors {
                    if let std::collections::hash_map::Entry::Vacant(entry) = dist.entry(next) {
                        entry.insert(d + 1);
                        queue.push_back(next);
                    }
                }
            }
        }

        dist
    }

    fn eccentricity(adj: &Connections, start: u64) -> Option<usize> {
        let dist = Self::distances(adj, start);
        if dist.len() == adj.len() {
            dist.values().copied().max()
        } else {
            None
        }
    }

    fn build_grid(connections: &Connections) -> Result<HashMap<u64, Coord>> {
        let mut corners: Vec<u64> = connections
            .iter()
            .filter(|(_, neighbors)| neighbors.len() == 2)
            .map(|(&node, _)| node)
            .collect();
        corners.sort_unstable();
        if corners.len() != 4 {
            bail!("expected 4 corners of a grid, found {}", corners.len());
        }

        let origin = corners[0];
        let from_origin = Self::distances(connections, origin);

        let &adjacent = corners[1..]
            .iter()
            .min_by_key(|&&corner| from_origin[&corner])
            .expect("there are 4 corners");
        let span = from_origin[&adjacent] as i64;
        let from_adjacent = Self::distances(connections, adjacent);

        let mut coords = HashMap::with_capacity(connections.len());
        for &node in connections.keys() {
            // from_origin = row + col, from_adjacent = row + (span - col)
            let doubled_col = from_origin[&node] as i64 - from_adjacent[&node] as i64 + span;
            if doubled_col < 0 || doubled_col % 2 != 0 {
                bail!("node {node} does not fit a grid layout");
            }
            let col = doubled_col / 2;
            let row = from_origin[&node] as i64 - col;
            if row < 0 {
                bail!("node {node} does not fit a grid layout");
            }
            coords.insert(node, (row, col));
        }

        for (&node, neighbors) in connections {
            let (row, col) = coords[&node];
            for &next in neighbors {
                let (next_row, next_col) = coords[&next];
                if (row - next_row).abs() + (col - next_col).abs() != 1 {
                    bail!("edge {node}-{next} is not orthogonal in the grid layout");
                }
            }
        }

        let unique: HashSet<Coord> = coords.values().copied().collect();
        if unique.len() != coords.len() {
            bail!("grid layout contains duplicate cells");
        }

        Ok(coords)
    }

    fn apply(matrix: &[[i64; 2]; 2], point: Coord) -> Coord {
        (
            matrix[0][0] * point.0 + matrix[0][1] * point.1,
            matrix[1][0] * point.0 + matrix[1][1] * point.1,
        )
    }

    fn orient_grid(
        coords: &HashMap<u64, Coord>,
        anchors: &[(u64, Coord); 3],
    ) -> Result<HashMap<u64, Coord>> {
        let [
            (first_id, first_target),
            (second_id, second_target),
            (third_id, third_target),
        ] = *anchors;

        for matrix in D4 {
            let first = Self::apply(&matrix, coords[&first_id]);
            let shift = (first_target.0 - first.0, first_target.1 - first.1);
            let transform = |point: Coord| {
                let p = Self::apply(&matrix, point);
                (p.0 + shift.0, p.1 + shift.1)
            };

            if transform(coords[&second_id]) == second_target
                && transform(coords[&third_id]) == third_target
            {
                return Ok(coords
                    .iter()
                    .map(|(&node, &point)| (node, transform(point)))
                    .collect());
            }
        }

        bail!("no rotation/reflection maps the anchors to the requested coordinates")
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

    fn part2(&self, input: &str) -> Result<String> {
        let target_node: u64 = 2026;
        let mut connections: HashMap<u64, HashSet<u64>> = HashMap::new();
        for line in input.lines() {
            Self::connect(&mut connections, line)?;
        }

        let coords = Self::build_grid(&connections)?;
        let oriented = Self::orient_grid(&coords, &[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))])?;

        let (x, y) = oriented[&target_node];

        Ok(format!("{x},{y}"))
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

    #[test]
    fn input_grid_builds_and_orients() {
        let input = include_str!("../../inputs/06.txt");
        let mut connections = HashMap::new();
        for line in input.lines() {
            Day06::connect(&mut connections, line).unwrap();
        }

        let coords = Day06::build_grid(&connections).unwrap();
        assert_eq!(coords.len(), 1681);

        let oriented =
            Day06::orient_grid(&coords, &[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]).unwrap();

        assert_eq!(oriented[&1], (47, 30));
        assert_eq!(oriented[&2], (29, 59));
        assert_eq!(oriented[&3], (56, 35));
        assert_eq!(
            oriented.values().copied().collect::<HashSet<_>>().len(),
            oriented.len()
        );
    }
}
