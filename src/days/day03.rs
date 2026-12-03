use crate::solution::Solution;
use anyhow::Result;

pub struct Day03;

impl Day03 {
    const SOLID: char = '#';

    fn parse_grid(input: &str) -> Vec<Vec<char>> {
        input
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| line.trim().chars().collect())
            .collect()
    }

    fn count_squares(grid: &[Vec<char>], include_rotated: bool) -> usize {
        let h = grid.len() as isize;
        let w = grid.first().map_or(0, |row| row.len()) as isize;
        let mut count = 0;

        for y in 0..h {
            for x in 0..w {
                if !Self::is_solid(grid, x, y) {
                    continue;
                }
                for dx in 1..w {
                    let max_dy = if include_rotated { h } else { 1 };
                    for dy in 0..max_dy {
                        if Self::is_solid(grid, x + dx, y + dy)
                            && Self::is_solid(grid, x - dy, y + dx)
                            && Self::is_solid(grid, x + dx - dy, y + dy + dx)
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }

    fn is_solid(grid: &[Vec<char>], x: isize, y: isize) -> bool {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return false;
        };
        grid.get(y)
            .and_then(|row| row.get(x))
            .is_some_and(|&c| c == Self::SOLID)
    }
}

impl Solution for Day03 {
    fn part1(&self, input: &str) -> Result<String> {
        let grid = Day03::parse_grid(input);
        Ok(Day03::count_squares(&grid, false).to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let grid = Day03::parse_grid(input);
        Ok(Day03::count_squares(&grid, true).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works() {
        assert_eq!(
            Day03
                .part1(
                    "#...#
        .....
        .....
        .....
        #...#"
                )
                .unwrap(),
            "1"
        );
    }

    #[test]
    fn part1_works_2() {
        assert_eq!(
            Day03
                .part1(
                    ".#..#
        .....
        .....
        .#..#
        ....."
                )
                .unwrap(),
            "1"
        );
    }

    #[test]
    fn part1_works_3() {
        assert_eq!(
            Day03
                .part1(
                    ".....
        .....
        .##..
        .##..
        ....."
                )
                .unwrap(),
            "1"
        );
    }

    #[test]
    fn part1_works_4() {
        assert_eq!(
            Day03
                .part1(
                    "#.###
        .##.#
        ##.##
        .#.#.
        .##.#"
                )
                .unwrap(),
            "1"
        );
    }

    #[test]
    fn part1_works_5() {
        assert_eq!(
            Day03
                .part1(
                    "#..#
        .##.
        .##.
        #..#"
                )
                .unwrap(),
            "2"
        );
    }

    #[test]
    fn part1_works_6() {
        assert_eq!(
            Day03
                .part1(
                    "#...#
        .....
        ..#.#
        .....
        #.#.#"
                )
                .unwrap(),
            "2"
        );
    }

    #[test]
    fn part1_works_7() {
        assert_eq!(
            Day03
                .part1(
                    "#...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#"
                )
                .unwrap(),
            "2"
        );
    }

    #[test]
    fn part1_works_8() {
        assert_eq!(
            Day03
                .part1(
                    ".##..
        .##.#
        .....
        #.##.
        ..##."
                )
                .unwrap(),
            "2"
        );
    }

    #[test]
    fn part1_works_9() {
        assert_eq!(
            Day03
                .part1(
                    "#.#.#
        .....
        #.#.#
        .....
        #.#.#"
                )
                .unwrap(),
            "5"
        );
    }

    #[test]
    fn part1_works_10() {
        assert_eq!(
            Day03
                .part1(
                    "#####
        #####
        #####
        #####
        #####"
                )
                .unwrap(),
            "30"
        );
    }

    #[test]
    fn part1_handles_newlines() {
        assert_eq!(
            Day03
                .part1(
                    "#.###
        .##.#
        ##.##
        .#.#.
        .##.#\n"
                )
                .unwrap(),
            "1"
        );
    }

    #[test]
    fn part2_works() {
        assert_eq!(
            Day03
                .part2(
                    "#...#
            .....
            .....
            .....
            #...#"
                )
                .unwrap(),
            "1"
        );
    }

    #[test]
    fn part2_works_2() {
        assert_eq!(
            Day03
                .part2(
                    ".#...
            ....#
            .....
            #....
            ...#."
                )
                .unwrap(),
            "1"
        );
    }

    #[test]
    fn part2_works_3() {
        assert_eq!(
            Day03
                .part2(
                    "..#..
            .....
            #...#
            .....
            ..#.."
                )
                .unwrap(),
            "1"
        );
    }

    #[test]
    fn part2_works_4() {
        assert_eq!(
            Day03
                .part2(
                    "....#..
            .......
            #......
            .......
            ......#
            .......
            ..#...."
                )
                .unwrap(),
            "1"
        );
    }

    #[test]
    fn part2_works_5() {
        assert_eq!(
            Day03
                .part2(
                    "#..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#"
                )
                .unwrap(),
            "6"
        );
    }

    #[test]
    fn part2_works_6() {
        assert_eq!(
            Day03
                .part2(
                    "..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#.."
                )
                .unwrap(),
            "6"
        );
    }

    #[test]
    fn part2_works_7() {
        assert_eq!(
            Day03
                .part2(
                    "#.###
            .##.#
            ##.##
            .#.#.
            .##.#"
                )
                .unwrap(),
            "5"
        );
    }

    #[test]
    fn part2_works_8() {
        assert_eq!(
            Day03
                .part2(
                    "#######
            #######
            #######
            #######
            #######
            #######
            #######"
                )
                .unwrap(),
            "196"
        );
    }
}
