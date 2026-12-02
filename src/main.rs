use anyhow::{Context, Result};
use std::time::Instant;
use std::{env, fs};

use aoc_2026::days::get_day;

fn main() -> anyhow::Result<()> {
    let mut args: Vec<_> = env::args().skip(1).collect();
    let skip_part2: bool = args.iter().any(|a| a == "--skip_part2");
    args.retain(|a| a != "--skip_part2");
    let mut args_iter = args.into_iter();

    let day: u8 = args_iter
        .next()
        .context("usage: cargo run -- <day> [input-path] [--skip_part2]")?
        .parse()?;

    let input_path = args_iter
        .next()
        .unwrap_or_else(|| format!("inputs/{day:02}.txt"));

    let input =
        fs::read_to_string(&input_path).with_context(|| format!("cannot read {input_path}"))?;

    let solution = get_day(day).context("day {day} is not implemented")?;

    let start = Instant::now();
    println!("Day {day:02} - part 1: {}", solution.part1(&input)?);
    println!("part 1 elapsed: {:?}", start.elapsed());
    if !skip_part2 {
        let start2 = Instant::now();
        println!("Day {day:02} - part 2: {}", solution.part2(&input)?);
        println!("part 2 elapsed: {:?}", start2.elapsed());
    }

    Ok(())
}
