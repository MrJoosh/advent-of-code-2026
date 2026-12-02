use std::collections::HashMap;

use anyhow::Result;

use crate::solution::Solution;

/// Day 01 scaffold. Replace the types and bodies when you start the puzzle.
pub struct Day01;

impl Solution for Day01 {
    type Input = String;
    type Output = u64;

    fn parse(raw: &str) -> Result<Self::Input> {
        Ok(raw.trim().to_owned())
    }

    fn part1(input: &Self::Input) -> Result<Self::Output> {
        let mut counts: HashMap<u64, u64> = HashMap::new();
        for s in input.split('\n') {
            let i: u64 = s.parse()?;
            match counts.get_mut(&i) {
                Some(count) => *count += 1,
                None => {
                    counts.insert(i, 1);
                }
            }
        }
        let mut counts_vec: Vec<(u64, u64)> = counts.iter().map(|(&p, &c)| (p, c)).collect();
        counts_vec.sort_unstable_by(|(a_sup, a_cnt), (b_sup, b_cnt)| {
            if a_cnt == b_cnt {
                a_sup.cmp(b_sup)
            } else {
                b_cnt.cmp(a_cnt)
            }
        });
        Ok(counts_vec[0].0 * counts_vec[1].0 * counts_vec[2].0)
    }

    fn part2(input: &Self::Input) -> Result<Self::Output> {
        let mut counts: HashMap<u64, u64> = HashMap::new();
        for s in input.split('\n') {
            let i: u64 = s.parse()?;
            match counts.get_mut(&i) {
                Some(count) => *count += 1,
                None => {
                    counts.insert(i, 1);
                }
            }
        }
        let mut counts_vec: Vec<(u64, u64)> = counts.iter().map(|(&p, &c)| (p, c)).collect();
        counts_vec.sort_unstable_by(|(a_sup, a_cnt), (b_sup, b_cnt)| {
            if a_cnt == b_cnt {
                a_sup.cmp(b_sup)
            } else {
                a_cnt.cmp(b_cnt)
            }
        });
        Ok(counts_vec[0].0 * counts_vec[1].0 * counts_vec[2].0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/samples/day01.txt");

    #[test]
    #[ignore = "implement day 01 before running this"]
    fn part1_sample() {
        let input = Day01::parse(SAMPLE).unwrap();
        assert_eq!(Day01::part1(&input).unwrap(), 76923790);
    }

    #[test]
    #[ignore = "implement day 01 before running this"]
    fn part2_sample() {
        let input = Day01::parse(SAMPLE).unwrap();
        assert_eq!(Day01::part2(&input).unwrap(), 117046800);
    }
}
