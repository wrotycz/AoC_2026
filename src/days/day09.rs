use crate::solution::Solution;
use anyhow::{Result, bail};

pub struct Day09;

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
struct Neighbour {
    char: char,
    direction: Direction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    UP,
    RIGHT,
    DOWN,
    LEFT,
}

struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    undo: Vec<(usize, usize, usize)>,
}

impl Dsu {
    fn new(len: usize) -> Self {
        Self {
            parent: (0..len).collect(),
            size: vec![1; len],
            undo: Vec::new(),
        }
    }

    fn find(&self, mut index: usize) -> usize {
        // No path compression, so rollback only has to undo the union records.
        while self.parent[index] != index {
            index = self.parent[index];
        }
        index
    }

    fn union(&mut self, first: usize, second: usize) -> bool {
        let mut first_root = self.find(first);
        let mut second_root = self.find(second);
        if first_root == second_root {
            return false;
        }
        if self.size[first_root] < self.size[second_root] {
            std::mem::swap(&mut first_root, &mut second_root);
        }
        self.undo
            .push((second_root, first_root, self.size[first_root]));
        self.parent[second_root] = first_root;
        self.size[first_root] += self.size[second_root];
        true
    }

    fn rollback(&mut self, mark: usize) {
        while self.undo.len() > mark {
            let (child, parent, size) = self.undo.pop().expect("undo log is not empty");
            self.parent[child] = child;
            self.size[parent] = size;
        }
    }
}

impl Day09 {
    fn fill_obvious_cells(grid: &mut Grid) {
        let mut reiterate = true;
        while reiterate {
            reiterate = false;
            for row in 0..grid.height {
                for col in 0..grid.width {
                    let neighbours = Self::find_possible_neighbours(grid, row, col);
                    let normalized_neighbours = Self::normalize_neighbours(neighbours);
                    if Self::modify_grid_if_needed(&mut *grid, row, col, normalized_neighbours) {
                        reiterate = true;
                    }
                }
            }
        }
    }

    fn calculate_cost(grid: &Grid) -> u64 {
        let mut cost = 0;
        for row in 0..grid.height {
            for col in 0..grid.width {
                cost += Self::cost_for(grid, row, col)
            }
        }
        cost
    }

    fn cost_for(grid: &Grid, row: usize, col: usize) -> u64 {
        let Some(char) = grid.get(row, col) else {
            return 0;
        };
        let pos_factor = (1 + row + col * 1000) as u64;
        let base: u64 = match char {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        };
        base * pos_factor
    }

    fn modify_grid_if_needed(
        grid: &mut Grid,
        row: usize,
        col: usize,
        neighbours: Vec<Neighbour>,
    ) -> bool {
        if neighbours.len() != 2 {
            return false;
        }
        let dirs = [neighbours[0].direction, neighbours[1].direction];
        let Some(shape) = Self::shape_char(dirs) else {
            return false;
        };
        grid[row][col] = shape;
        true
    }

    // if neighbors force specific connection return just those two
    fn normalize_neighbours(neighbours: Vec<Neighbour>) -> Vec<Neighbour> {
        if neighbours.len() < 3 {
            return neighbours;
        }
        let forced: Vec<Direction> = neighbours
            .iter()
            .filter(|n| n.char != '.')
            .map(|n| n.direction)
            .collect();

        if forced.len() == 2 {
            neighbours
                .into_iter()
                .filter(|n| forced.contains(&n.direction))
                .collect()
        } else {
            neighbours
        }
    }

    fn find_possible_neighbours(grid: &Grid, row: usize, col: usize) -> Vec<Neighbour> {
        if grid.get(row, col) != Some('.') {
            return vec![];
        }

        let up: Option<Neighbour> = row
            .checked_sub(1)
            .and_then(|r| grid.get(r, col))
            .map(|cell| Neighbour {
                char: cell,
                direction: Direction::UP,
            })
            .filter(|n| n.char == '.' || n.char == '|' || n.char == 'F' || n.char == '7');
        let right: Option<Neighbour> = grid
            .get(row, col + 1)
            .map(|cell| Neighbour {
                char: cell,
                direction: Direction::RIGHT,
            })
            .filter(|n| n.char == '.' || n.char == '-' || n.char == 'J' || n.char == '7');
        let down: Option<Neighbour> = grid
            .get(row + 1, col)
            .map(|cell| Neighbour {
                char: cell,
                direction: Direction::DOWN,
            })
            .filter(|n| n.char == '.' || n.char == '|' || n.char == 'J' || n.char == 'L');
        let left: Option<Neighbour> = col
            .checked_sub(1)
            .and_then(|c| grid.get(row, c))
            .map(|cell| Neighbour {
                char: cell,
                direction: Direction::LEFT,
            })
            .filter(|n| n.char == '.' || n.char == '-' || n.char == 'F' || n.char == 'L');
        [up, right, down, left].into_iter().flatten().collect()
    }

    fn shape_char(shape: [Direction; 2]) -> Option<char> {
        match shape {
            [Direction::UP, Direction::RIGHT] | [Direction::RIGHT, Direction::UP] => Some('L'),
            [Direction::RIGHT, Direction::DOWN] | [Direction::DOWN, Direction::RIGHT] => Some('F'),
            [Direction::DOWN, Direction::LEFT] | [Direction::LEFT, Direction::DOWN] => Some('7'),
            [Direction::LEFT, Direction::UP] | [Direction::UP, Direction::LEFT] => Some('J'),
            [Direction::UP, Direction::DOWN] | [Direction::DOWN, Direction::UP] => Some('|'),
            [Direction::RIGHT, Direction::LEFT] | [Direction::LEFT, Direction::RIGHT] => Some('-'),
            _ => None,
        }
    }

    fn neighbour(row: usize, col: usize, direction: Direction) -> Option<(usize, usize)> {
        match direction {
            Direction::UP => row.checked_sub(1).map(|row| (row, col)),
            Direction::RIGHT => Some((row, col + 1)),
            Direction::DOWN => Some((row + 1, col)),
            Direction::LEFT => col.checked_sub(1).map(|col| (row, col)),
        }
    }

    fn openings(cell: char) -> &'static [Direction] {
        match cell {
            '|' => &[Direction::UP, Direction::DOWN],
            '-' => &[Direction::LEFT, Direction::RIGHT],
            'F' => &[Direction::DOWN, Direction::RIGHT],
            '7' => &[Direction::DOWN, Direction::LEFT],
            'L' => &[Direction::UP, Direction::RIGHT],
            'J' => &[Direction::UP, Direction::LEFT],
            _ => &[],
        }
    }

    fn build_dsu(grid: &Grid) -> Dsu {
        let mut dsu = Dsu::new(grid.width * grid.height);
        for row in 0..grid.height {
            for col in 0..grid.width {
                let Some(cell) = grid.get(row, col) else {
                    continue;
                };
                for &direction in Self::openings(cell) {
                    let Some((next_row, next_col)) = Self::neighbour(row, col, direction) else {
                        continue;
                    };
                    let Some(next_cell) = grid.get(next_row, next_col) else {
                        continue;
                    };
                    if next_cell == '.' || next_cell == '#' || (row, col) > (next_row, next_col) {
                        continue;
                    }
                    dsu.union(row * grid.width + col, next_row * grid.width + next_col);
                }
            }
        }
        dsu
    }

    fn count_dots(grid: &Grid) -> usize {
        grid.cells.iter().filter(|&&cell| cell == '.').count()
    }

    fn all_connected(grid: &Grid, dsu: &Dsu) -> bool {
        let mut first_root = None;
        for row in 0..grid.height {
            for col in 0..grid.width {
                if grid.get(row, col) == Some('#') {
                    continue;
                }
                let root = dsu.find(row * grid.width + col);
                match first_root {
                    None => first_root = Some(root),
                    Some(known) if root != known => return false,
                    Some(_) => {}
                }
            }
        }
        true
    }

    fn candidate_shapes(neighbours: &[Neighbour]) -> Vec<[Direction; 2]> {
        let forced: Vec<Direction> = neighbours
            .iter()
            .filter(|neighbour| neighbour.char != '.')
            .map(|neighbour| neighbour.direction)
            .collect();
        let mut shapes = Vec::new();
        for (index, first) in neighbours.iter().enumerate() {
            for second in neighbours.iter().skip(index + 1) {
                let shape = [first.direction, second.direction];
                if forced.iter().all(|direction| shape.contains(direction)) {
                    shapes.push(shape);
                }
            }
        }
        shapes
    }

    fn place_shape(
        grid: &mut Grid,
        dsu: &mut Dsu,
        row: usize,
        col: usize,
        shape: [Direction; 2],
    ) -> bool {
        let index = row * grid.width + col;
        let undo_mark = dsu.undo.len();
        let mut closes_cycle = false;

        for direction in shape {
            let Some((next_row, next_col)) = Self::neighbour(row, col, direction) else {
                continue;
            };
            match grid.get(next_row, next_col) {
                Some('.') | None => {}
                Some(_) => {
                    if !dsu.union(index, next_row * grid.width + next_col) {
                        closes_cycle = true;
                    }
                }
            }
        }

        // A cycle may only close the final loop, i.e. when no other dot is left.
        if closes_cycle && !(Self::count_dots(grid) == 1 && Self::all_connected(grid, dsu)) {
            dsu.rollback(undo_mark);
            return false;
        }

        grid[row][col] = Self::shape_char(shape).expect("candidate shapes always map to a char");
        true
    }

    fn rollback_applied(grid: &mut Grid, dsu: &mut Dsu, applied: &[(usize, usize, usize)]) {
        for &(row, col, undo_mark) in applied.iter().rev() {
            grid[row][col] = '.';
            dsu.rollback(undo_mark);
        }
    }

    fn solve_loop(grid: &mut Grid, dsu: &mut Dsu) -> bool {
        let mut applied: Vec<(usize, usize, usize)> = Vec::new();

        loop {
            let mut changed = false;
            let mut best: Option<(usize, usize, Vec<[Direction; 2]>)> = None;

            for row in 0..grid.height {
                for col in 0..grid.width {
                    if grid.get(row, col) != Some('.') {
                        continue;
                    }
                    let neighbours = Self::find_possible_neighbours(grid, row, col);
                    let shapes = Self::candidate_shapes(&neighbours);
                    if shapes.is_empty() {
                        Self::rollback_applied(grid, dsu, &applied);
                        return false;
                    }
                    if shapes.len() == 1 {
                        let undo_mark = dsu.undo.len();
                        if !Self::place_shape(grid, dsu, row, col, shapes[0]) {
                            Self::rollback_applied(grid, dsu, &applied);
                            return false;
                        }
                        applied.push((row, col, undo_mark));
                        changed = true;
                        continue;
                    }
                    if best
                        .as_ref()
                        .is_none_or(|(_, _, known)| known.len() > shapes.len())
                    {
                        best = Some((row, col, shapes));
                    }
                }
            }

            if changed {
                continue;
            }

            let Some((row, col, shapes)) = best else {
                let solved = Self::all_connected(grid, dsu);
                if !solved {
                    Self::rollback_applied(grid, dsu, &applied);
                }
                return solved;
            };

            for shape in shapes {
                let undo_mark = dsu.undo.len();
                if Self::place_shape(grid, dsu, row, col, shape) && Self::solve_loop(grid, dsu) {
                    return true;
                }
                grid[row][col] = '.';
                dsu.rollback(undo_mark);
            }

            Self::rollback_applied(grid, dsu, &applied);
            return false;
        }
    }
}

impl Solution for Day09 {
    fn part1(&self, input: &str) -> Result<String> {
        let mut grid: Grid = Grid::parse(input);
        Self::fill_obvious_cells(&mut grid);
        Ok(Self::calculate_cost(&grid).to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let mut grid = Grid::parse(input);
        Self::fill_obvious_cells(&mut grid);
        let mut dsu = Self::build_dsu(&grid);
        if !Self::solve_loop(&mut grid, &mut dsu) {
            bail!("no completion forms a single closed circuit");
        }
        Ok(Self::calculate_cost(&grid).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works() {
        assert_eq!(
            Day09
                .part1(
                    "..........
                    .|.F..|...
                    ..|....-..
                    ...L.F-..J
                    L...#...-.
                    .....-...|
                    ..7#L..|..
                    |.........
                    ..||..-.-.
                    .........."
                )
                .unwrap(),
            "1853455"
        );
    }

    #[test]
    fn part2_works() {
        assert_eq!(
            Day09
                .part2(
                    "..........
                    .|.F..|...
                    ..|....-..
                    ...L.F-..J
                    L...#...-.
                    .....-...|
                    ..7#L..|..
                    |.........
                    ..||..-.-.
                    .........."
                )
                .unwrap(),
            "2663193"
        );
    }
}
