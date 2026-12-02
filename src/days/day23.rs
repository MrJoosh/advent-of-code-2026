use anyhow::{Result, bail};

use crate::solution::Solution;

/// Day 23 scaffold. Replace the types and bodies when you start the puzzle.
pub struct Day23;

impl Solution for Day23 {
    type Input = String;
    type Output = u64;

    fn parse(raw: &str) -> Result<Self::Input> {
        Ok(raw.trim().to_owned())
    }

    fn part1(_input: &Self::Input) -> Result<Self::Output> {
        bail!("day 23 part 1 is not implemented yet")
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output> {
        bail!("day 23 part 2 is not implemented yet")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/samples/day23.txt");

    #[test]
    #[ignore = "implement day 23 before running this"]
    fn part1_sample() {
        let input = Day23::parse(SAMPLE).unwrap();
        assert_eq!(Day23::part1(&input).unwrap(), 0);
    }

    #[test]
    #[ignore = "implement day 23 before running this"]
    fn part2_sample() {
        let input = Day23::parse(SAMPLE).unwrap();
        assert_eq!(Day23::part2(&input).unwrap(), 0);
    }
}
