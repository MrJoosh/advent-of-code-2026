use anyhow::{Result, bail};

use crate::solution::Solution;

/// Day 02 scaffold. Replace the types and bodies when you start the puzzle.
pub struct Day02;

impl Solution for Day02 {
    type Input = String;
    type Output = u64;

    fn parse(raw: &str) -> Result<Self::Input> {
        Ok(raw.trim().to_owned())
    }

    fn part1(input: &Self::Input) -> Result<Self::Output> {
        let pattern = "roygbv";
        let mut curr: usize = 0;
        let mut total: u64 = 0;
        for s in input.split("") {
            if s == "" {
                continue;
            }
            let new = pattern.find(s).unwrap();
            let mut steps: i64 = new as i64 - curr as i64;
            if new <= curr {
                steps += 6;
            }
            total += steps as u64;
            curr = new;
        }
        Ok(total)
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output> {
        bail!("day 02 part 2 is not implemented yet")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/samples/day02.txt");

    #[test]
    #[ignore = "implement day 02 before running this"]
    fn part1_sample() {
        let input = Day02::parse(SAMPLE).unwrap();
        assert_eq!(Day02::part1(&input).unwrap(), 0);
    }

    #[test]
    #[ignore = "implement day 02 before running this"]
    fn part2_sample() {
        let input = Day02::parse(SAMPLE).unwrap();
        assert_eq!(Day02::part2(&input).unwrap(), 0);
    }
}
