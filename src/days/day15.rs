use anyhow::{bail, Result};

use crate::solution::Solution;

/// Day 15 scaffold. Replace the types and bodies when you start the puzzle.
pub struct Day15;

impl Solution for Day15 {
    type Input = String;
    type Output = u64;

    fn parse(raw: &str) -> Result<Self::Input> {
        Ok(raw.trim().to_owned())
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output> {
        bail!("day 15 part 1 is not implemented yet")
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output> {
        bail!("day 15 part 2 is not implemented yet")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/samples/day15.txt");

    #[test]
    #[ignore = "implement day 15 before running this"]
    fn part1_sample() {
        let input = Day15::parse(SAMPLE).unwrap();
        assert_eq!(Day15::part1(&input).unwrap(), 0);
    }

    #[test]
    #[ignore = "implement day 15 before running this"]
    fn part2_sample() {
        let input = Day15::parse(SAMPLE).unwrap();
        assert_eq!(Day15::part2(&input).unwrap(), 0);
    }
}
