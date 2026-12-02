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
    fn part1_sample() {
        let input = Day01::parse(SAMPLE).unwrap();
        assert_eq!(Day01::part1(&input).unwrap(), 186276);
    }

    #[test]
    fn part2_sample() {
        let input = Day01::parse(SAMPLE).unwrap();
        assert_eq!(Day01::part2(&input).unwrap(), 193050);
    }

    #[test]
    fn fewer_than_3_values() {
        let input = Day01::parse("123\n123\n123\n123\n").unwrap();
        assert!(
            Day01::part1(&input)
                .unwrap_err()
                .to_string()
                .contains("expected at least 3")
        );
        assert!(
            Day01::part2(&input)
                .unwrap_err()
                .to_string()
                .contains("expected at least 3")
        )
    }

    #[test]
    fn tied_counts() {
        let input = Day01::parse("1\n2\n2\n2\n2\n2\n3\n3\n3\n3\n3\n4\n4\n4\n4\n4\n").unwrap();
        assert_eq!(Day01::part1(&input).unwrap(), 24);
        assert_eq!(Day01::part2(&input).unwrap(), 6);
    }

    #[test]
    fn single_line() {
        let input = Day01::parse("123").unwrap();
        assert!(
            Day01::part1(&input)
                .unwrap_err()
                .to_string()
                .contains("expected at least 3")
        );
        assert!(
            Day01::part2(&input)
                .unwrap_err()
                .to_string()
                .contains("expected at least 3")
        )
    }

    #[test]
    fn blank_input() {
        let input = Day01::parse("").unwrap();
        assert!(
            Day01::part1(&input)
                .unwrap_err()
                .to_string()
                .contains("expected at least 3")
        );
        assert!(
            Day01::part2(&input)
                .unwrap_err()
                .to_string()
                .contains("expected at least 3")
        )
    }

    #[test]
    fn non_int_input() {
        let err = Day01::parse("1\n2\nbar\n").unwrap_err();

        assert!(
            err.to_string().contains("could not parse"),
            "unexpected error: {err}"
        );
        assert!(
            err.to_string().contains("\"bar\""),
            "error should mention the bad line: {err}"
        );
    }
}
