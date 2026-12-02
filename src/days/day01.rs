use std::collections::HashMap;

use anyhow::{Context, Result, bail};

use crate::solution::Solution;

/// Day 01: Dusty Shed
pub struct Day01;

impl Solution for Day01 {
    type Input = Vec<u64>;
    type Output = u128;

    fn parse(raw: &str) -> Result<Self::Input> {
        raw.trim()
            .lines()
            .map(|line| {
                line.parse::<u64>()
                    .with_context(|| format!("could not parse {line:?} as u64"))
            })
            .collect()
    }

    fn part1(input: &Self::Input) -> Result<Self::Output> {
        product_of_three(input, Rank::MostCommon)
    }

    fn part2(input: &Self::Input) -> Result<Self::Output> {
        product_of_three(input, Rank::LeastCommon)
    }
}

enum Rank {
    MostCommon,
    LeastCommon,
}

fn value_counts(input: &[u64]) -> Vec<(u64, u64)> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for &value in input {
        *counts.entry(value).or_default() += 1;
    }
    counts.into_iter().collect()
}

fn product_of_three(input: &[u64], rank: Rank) -> Result<u128> {
    let mut counts_vec = value_counts(input);
    match rank {
        Rank::MostCommon => {
            counts_vec.sort_unstable_by(|(value_a, count_a), (value_b, count_b)| {
                count_b.cmp(count_a).then(value_a.cmp(value_b))
            })
        }
        Rank::LeastCommon => {
            counts_vec.sort_unstable_by(|(value_a, count_a), (value_b, count_b)| {
                count_a.cmp(count_b).then(value_a.cmp(value_b))
            })
        }
    }

    let [first, second, third, ..] = counts_vec.as_slice() else {
        bail!("expected at least 3 distinct values");
    };
    Ok(first.0 as u128 * second.0 as u128 * third.0 as u128)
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
