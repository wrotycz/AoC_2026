use crate::solution::Solution;
use anyhow::{Result, bail};

pub struct Day08;

struct Input {
    seed: String,
    pswd_start: usize,
    pswd_len: usize,
}

impl Day08 {
    fn build_word(seed: &str, target_min_len: usize) -> Result<String> {
        let mut word = String::from(seed);
        let mut i = 1;
        while word.len() < target_min_len {
            let chunk: String = word.chars().skip(i - 1).take(i).collect();
            let reversed: String = chunk.chars().rev().collect();
            word.push_str(&reversed);
            i += 1;
        }

        Ok(word)
    }

    fn parse_input(input: &str) -> Result<Input> {
        let splitted: Vec<&str> = input.split("\n").collect();
        let Some(first_line) = splitted.get(0) else {
            bail!("input first line is missing")
        };
        let Some(sec_line) = splitted.get(1) else {
            bail!("input second line is missing")
        };
        let Some(third_line) = splitted.get(2) else {
            bail!("input third line is missing")
        };
        let result = Input {
            seed: Self::parse_input_line(first_line)?.to_string(),
            pswd_start: Self::parse_input_line(sec_line)?.parse()?,
            pswd_len: Self::parse_input_line(third_line)?.parse()?,
        };
        Ok(result)
    }

    fn parse_input_line(line: &str) -> Result<&str> {
        let Some((_, right)) = line.trim().split_once(": ") else {
            bail!("no colon delimiter in input line")
        };
        Ok(right)
    }
}

impl Solution for Day08 {
    fn part1(&self, input: &str) -> Result<String> {
        let input = Self::parse_input(input)?;

        let word = Self::build_word(&input.seed, input.pswd_start + input.pswd_len)?;

        Ok(word
            .chars()
            .skip(input.pswd_start - 1)
            .take(input.pswd_len)
            .collect())
    }

    fn part2(&self, input: &str) -> Result<String> {
        let input = Self::parse_input(input)?;
        let pswd_start_add: usize = 100000000000000;

        let seed_len = input.seed.len();
        let target_pos = input.pswd_start + pswd_start_add - 1;

        // Chunk i has length i, so after i chunks the word has
        // seed_len + 1 + 2 + ... + i = seed_len + i*(i+1)/2 chars, and
        // chunk i occupies [seed_len + (i-1)*i/2, seed_len + i*(i+1)/2).
        // Binary search for the chunk that contains target_pos.
        let mut lo = 1;
        let mut hi = 1;
        while seed_len + hi * (hi + 1) / 2 <= target_pos {
            hi *= 2;
        }
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if seed_len + mid * (mid + 1) / 2 > target_pos {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        let chunk_idx = lo;
        let chunk_start = seed_len + (chunk_idx - 1) * chunk_idx / 2;
        let local_offset = target_pos - chunk_start;

        // Chunk i is the reverse of word[i-1 .. 2*i-1], i.e. it is built from
        // the *beginning* of the word, not from its tail. To compute it we only
        // need the word prefix of length 2*chunk_idx, which is created after
        // just ~sqrt(chunk_idx) appended chunks (a few thousand, not billions).
        let mut extra_chunks = 0;
        let mut available = chunk_idx;
        while available < local_offset + input.pswd_len {
            extra_chunks += 1;
            available += chunk_idx + extra_chunks;
        }
        let prefix = Self::build_word(&input.seed, 2 * (chunk_idx + extra_chunks))?;

        // Collect the chunk containing the answer (plus one more if the answer
        // would cross the chunk boundary) and slice the answer out of it.
        let mut tail = String::new();
        for idx in chunk_idx..=chunk_idx + extra_chunks {
            let chunk: String = prefix.chars().skip(idx - 1).take(idx).collect();
            tail.extend(chunk.chars().rev());
        }

        Ok(tail
            .chars()
            .skip(local_offset)
            .take(input.pswd_len)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works() {
        assert_eq!(
            Day08
                .part1(
                    "Seed: abcde
                    Password start: 60
                    Password length: 8"
                )
                .unwrap(),
            "dceacbed"
        );
    }

    #[test]
    fn part2_works() {
        assert_eq!(
            Day08
                .part2(
                    "Seed: abcde
                    Password start: 60
                    Password length: 8"
                )
                .unwrap(),
            "edebcaac"
        );
    }
}
