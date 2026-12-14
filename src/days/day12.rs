use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use anyhow::{Result, bail};

use crate::solution::Solution;

pub struct Day12;

#[derive(Clone)]
struct Grid {
    cells: Vec<char>,
    width: usize,
    height: usize,
}

#[derive(Clone)]
struct Schema {
    name: char,
    recursive: Grid,
    mundane: Grid,
}

const PATH: char = '.';

const LEFT: usize = 0;
const RIGHT: usize = 1;
const TOP: usize = 2;
const BOTTOM: usize = 3;
const PORT_COUNT: usize = 4;
const INF: u64 = u64::MAX / 4;

type Summary = [[u64; PORT_COUNT]; PORT_COUNT];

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

impl Day12 {
    fn mundane_summary(grid: &Grid) -> Result<Summary> {
        let portals = [
            (grid.height / 2, 0),
            (grid.height / 2, grid.width - 1),
            (0, grid.width / 2),
            (grid.height - 1, grid.width / 2),
        ];
        let mut summary = [[INF; PORT_COUNT]; PORT_COUNT];
        for (from, &start) in portals.iter().enumerate() {
            summary[from] = Self::portal_distances(grid, start)?;
        }
        Ok(summary)
    }

    fn portal_distances(grid: &Grid, start: (usize, usize)) -> Result<[u64; PORT_COUNT]> {
        if grid.get(start.0, start.1) != Some(PATH) {
            bail!("portal is not a path");
        }
        let mut dist = vec![None; grid.width * grid.height];
        let mut queue = VecDeque::from([start]);
        dist[start.0 * grid.width + start.1] = Some(0);

        while let Some((row, col)) = queue.pop_front() {
            let distance = dist[row * grid.width + col].unwrap_or(0);
            let neighbours = [
                row.checked_sub(1).map(|row| (row, col)),
                Some((row + 1, col)),
                col.checked_sub(1).map(|col| (row, col)),
                Some((row, col + 1)),
            ];
            for (next_row, next_col) in neighbours.into_iter().flatten() {
                if grid.get(next_row, next_col) != Some(PATH) {
                    continue;
                }
                let index = next_row * grid.width + next_col;
                if dist[index].is_none() {
                    dist[index] = Some(distance + 1);
                    queue.push_back((next_row, next_col));
                }
            }
        }

        let portals = [
            (grid.height / 2, 0),
            (grid.height / 2, grid.width - 1),
            (0, grid.width / 2),
            (grid.height - 1, grid.width / 2),
        ];
        Ok(portals.map(|(row, col)| dist[row * grid.width + col].unwrap_or(INF)))
    }

    fn compose(recursive: &Grid, previous: &HashMap<char, Summary>) -> Result<Summary> {
        if recursive.width != recursive.height {
            bail!("recursive grid must be square");
        }
        let size = recursive.height;
        let node = |row: usize, col: usize, port: usize| (row * size + col) * PORT_COUNT + port;
        let mut graph: Vec<Vec<(usize, u64)>> = vec![vec![]; size * size * PORT_COUNT];

        for row in 0..size {
            for col in 0..size {
                let Some(cell) = recursive.get(row, col) else {
                    bail!("recursive cell not found");
                };
                let Some(summary) = previous.get(&cell) else {
                    bail!("missing schema for '{cell}'");
                };

                // Summaries are metric closures, so edges between finite pairs preserve distances.
                for (from, distances) in summary.iter().enumerate() {
                    for (to, &distance) in distances.iter().enumerate() {
                        if from != to && distance < INF {
                            graph[node(row, col, from)].push((node(row, col, to), distance));
                        }
                    }
                }

                // Adjacent tiles connect their facing portals with one step.
                if col + 1 < size {
                    let left = node(row, col, RIGHT);
                    let right = node(row, col + 1, LEFT);
                    graph[left].push((right, 1));
                    graph[right].push((left, 1));
                }
                if row + 1 < size {
                    let top = node(row, col, BOTTOM);
                    let bottom = node(row + 1, col, TOP);
                    graph[top].push((bottom, 1));
                    graph[bottom].push((top, 1));
                }
            }
        }

        let middle = size / 2;
        let terminals = [
            node(middle, 0, LEFT),
            node(middle, size - 1, RIGHT),
            node(0, middle, TOP),
            node(size - 1, middle, BOTTOM),
        ];
        let mut summary = [[INF; PORT_COUNT]; PORT_COUNT];
        for (from, &source) in terminals.iter().enumerate() {
            let distances = Self::dijkstra(&graph, source);
            for (to, &target) in terminals.iter().enumerate() {
                summary[from][to] = distances[target];
            }
        }
        Ok(summary)
    }

    fn dijkstra(graph: &[Vec<(usize, u64)>], source: usize) -> Vec<u64> {
        let mut dist = vec![INF; graph.len()];
        dist[source] = 0;
        let mut queue = BinaryHeap::from([(Reverse(0), source)]);

        while let Some((Reverse(distance), vertex)) = queue.pop() {
            if distance != dist[vertex] {
                continue;
            }
            for &(next, weight) in &graph[vertex] {
                let candidate = distance.saturating_add(weight);
                if candidate < dist[next] {
                    dist[next] = candidate;
                    queue.push((Reverse(candidate), next));
                }
            }
        }
        dist
    }

    fn build_summaries(
        schemas: &HashMap<char, Schema>,
        levels: usize,
    ) -> Result<HashMap<char, Summary>> {
        let mut summaries = HashMap::with_capacity(schemas.len());
        for (&name, schema) in schemas {
            summaries.insert(name, Self::mundane_summary(&schema.mundane)?);
        }

        for _ in 0..levels {
            let mut next = HashMap::with_capacity(schemas.len());
            for (&name, schema) in schemas {
                next.insert(name, Self::compose(&schema.recursive, &summaries)?);
            }
            summaries = next;
        }
        Ok(summaries)
    }

    fn parse_input(input: &str) -> Result<HashMap<char, Schema>> {
        let mut result = HashMap::new();
        for part in input.split("\n\n\n").filter(|part| !part.trim().is_empty()) {
            let schema = Self::parse_schema_input(part)?;
            result.insert(schema.name, schema);
        }
        Ok(result)
    }

    fn parse_schema_input(input: &str) -> Result<Schema> {
        let splitted: Vec<&str> = input
            .split("\n\n")
            .filter(|part| !part.trim().is_empty())
            .collect();
        if splitted.len() < 3 {
            bail!("incomplete schema");
        }
        let name = Self::parse_name_part(splitted[0])?;
        let recursive = Grid::parse(splitted[1]);
        let mundane = Grid::parse(splitted[2]);
        Ok(Schema {
            name,
            recursive,
            mundane,
        })
    }

    fn parse_name_part(line: &str) -> Result<char> {
        let Some(name) = line.split('"').nth(1) else {
            bail!("Name not found");
        };
        let Some(name) = name.chars().next() else {
            bail!("Name not found");
        };
        Ok(name)
    }
}

impl Solution for Day12 {
    fn part1(&self, input: &str) -> Result<String> {
        let schemas = Self::parse_input(input)?;
        // recurse(..., 8) followed by mundenize equals 9 compositions from mundane tiles.
        let summaries = Self::build_summaries(&schemas, 9)?;
        let Some(summary) = summaries.get(&'T') else {
            bail!("cannot find T schema");
        };
        let distance = summary[LEFT][RIGHT];
        if distance >= INF {
            bail!("no path found");
        }
        Ok(distance.to_string())
    }

    fn part2(&self, _input: &str) -> Result<String> {
        bail!("there is no part 2");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Room "T":

    92tt9
    2929t
    TTt2T
    ttt29
    99t9t

    ##.##
    ##..#
    ..#..
    #...#
    ##.##


    Room "t":

    t9tt9
    9t2tt
    t9t9t
    tt22t
    9tt29

    ##.##
    ##..#
    ..#..
    #..##
    ##.##


    Room "9":

    92229
    ttt9t
    t2ttt
    t9t29
    9tt9t

    ##.##
    ###.#
    ..#..
    #.###
    ##.##


    Room "2":

    92299
    222t2
    222t2
    9t222
    29229

    ##.##
    #..##
    ..#..
    ##..#
    ##.##"#;

    #[test]
    fn part1_works() {
        assert_eq!(Day12.part1(EXAMPLE).unwrap(), "19472200");
    }
}
