use anyhow::Result;

pub trait Solution {
    fn part1(&self, input: &str) -> Result<String>;
    fn part2(&self, input: &str) -> Result<String>;
}
