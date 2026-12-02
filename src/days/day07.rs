use anyhow::{bail, Result};

use crate::solution::Solution;

/// Day 07 scaffold. Replace the types and bodies when you start the puzzle.
pub struct Day07;

impl Solution for Day07 {
    type Input = String;
    type Output = u64;

    fn parse(raw: &str) -> Result<Self::Input> {
        Ok(raw.trim().to_owned())
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output> {
        bail!("day 07 part 1 is not implemented yet")
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output> {
        bail!("day 07 part 2 is not implemented yet")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/samples/day07.txt");

    #[test]
    #[ignore = "implement day 07 before running this"]
    fn part1_sample() {
        let input = Day07::parse(SAMPLE).unwrap();
        assert_eq!(Day07::part1(&input).unwrap(), 0);
    }

    #[test]
    #[ignore = "implement day 07 before running this"]
    fn part2_sample() {
        let input = Day07::parse(SAMPLE).unwrap();
        assert_eq!(Day07::part2(&input).unwrap(), 0);
    }
}
