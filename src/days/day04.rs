use crate::solution::Solution;
use anyhow::Result;

pub struct Day04;

impl Day04 {
    fn find_l(line: &str) -> usize {
        let mut l = 1;
        while !Self::check(line, l) {
            l += 1;
        }
        l
    }

    fn check(line: &str, l: usize) -> bool {
        let mut colors: Vec<Option<char>> = vec![None; l];
        for (i, c) in line.chars().enumerate() {
            if c == '?' {
                continue;
            }
            let n = i % l;
            let Some(found_c) = colors[n] else {
                colors[n] = Some(c);
                continue;
            };
            if found_c != c {
                return false;
            }
        }

        true
    }
}

impl Solution for Day04 {
    fn part1(&self, input: &str) -> Result<String> {
        let mut sum = 0;
        for line in input.lines() {
            sum += Self::find_l(line.trim());
        }
        Ok(sum.to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let joined_input: String = input.lines().map(str::trim).collect();
        Ok(Self::find_l(&joined_input).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works() {
        assert_eq!(Day04.part1("rgbrgbrgbr").unwrap(), "3");
    }

    #[test]
    fn part1_works_2() {
        assert_eq!(Day04.part1("?rv").unwrap(), "2");
    }

    #[test]
    fn part1_works_3() {
        assert_eq!(Day04.part1("o??v???y").unwrap(), "5");
    }

    #[test]
    fn part1_works_4() {
        assert_eq!(Day04.part1("??bg?v??").unwrap(), "4");
    }

    #[test]
    fn part1_works_5() {
        assert_eq!(Day04.part1("??b?????").unwrap(), "1");
    }

    #[test]
    fn part1_works_6() {
        assert_eq!(Day04.part1("???").unwrap(), "1");
    }

    #[test]
    fn part1_works_7() {
        assert_eq!(
            Day04
                .part1(
                    "rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???"
                )
                .unwrap(),
            "16"
        );
    }

    #[test]
    fn part2_works() {
        assert_eq!(
            Day04
                .part2(
                    "rro??
                    ?g
                    ?g???
                    ??r?????
                    ??g?
                    ??
                    yy?v?o
                    ???v
                    b?g??
                    ?y??v?or
                    ????r?o
                    ??
                    ?????
                    ?r??v?r"
                )
                .unwrap(),
            "16"
        );
    }
}
