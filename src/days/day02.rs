use std::cmp::Reverse;

use anyhow::{Context, Result, bail};

use crate::solution::Solution;

/// Day 2: Fulminating Farmland
pub struct Day02;
const SYMBOLS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const WRAP_SIZE: usize = SYMBOLS.len();
const START: usize = 0; // Always starts on an 'r'

impl Solution for Day02 {
    type Input = Vec<usize>;
    type Output = usize;

    fn parse(raw: &str) -> Result<Self::Input> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            bail!("input is empty")
        }
        trimmed
            .chars()
            .map(|c| {
                SYMBOLS
                    .iter()
                    .position(|&symbol| symbol == c)
                    .with_context(|| format!("invalid symbol {c:?}"))
            })
            .collect()
    }

    fn part1(input: &Self::Input) -> Result<Self::Output> {
        Ok(total_movement(input))
    }

    fn part2(input: &Self::Input) -> Result<Self::Output> {
        let mut ordered = input.clone();
        ordered.sort_unstable_by_key(|&index| Reverse(part2_rank(index)));
        Self::part1(&ordered)
    }
}

fn total_movement(sequence: &[usize]) -> usize {
    let mut curr: usize = START;
    let mut total: usize = 0;
    for &index in sequence {
        let steps = if index <= curr {
            WRAP_SIZE - curr + index
        } else {
            index - curr
        };
        total += steps;
        curr = index;
    }
    total
}

fn part2_rank(index: usize) -> usize {
    // This ranking funtion maked 'r' sort first when reversed, as this is the longest first step
    // possible.
    if index == START { WRAP_SIZE } else { index }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/samples/day02.txt");

    #[test]
    fn part1_sample() {
        let input = Day02::parse(SAMPLE).unwrap();
        assert_eq!(Day02::part1(&input).unwrap(), 30);
    }

    #[test]
    fn part2_sample() {
        let input = Day02::parse(SAMPLE).unwrap();
        assert_eq!(Day02::part2(&input).unwrap(), 31);
    }

    #[test]
    fn groovy_yoyo() {
        let input = Day02::parse("groovyyoyo").unwrap();
        assert_eq!(Day02::part1(&input).unwrap(), 37);
        assert_eq!(Day02::part2(&input).unwrap(), 55);
    }

    #[test]
    fn single_instruction() {
        let input = Day02::parse("g").unwrap();
        assert_eq!(Day02::part1(&input).unwrap(), 3);
        assert_eq!(Day02::part2(&input).unwrap(), 3);
    }

    #[test]
    fn repeated_symbols() {
        let input = Day02::parse("ggg").unwrap();
        assert_eq!(Day02::part1(&input).unwrap(), 15);
        assert_eq!(Day02::part2(&input).unwrap(), 15);
    }

    #[test]
    fn every_symbol_once() {
        let input = Day02::parse("oygbvr").unwrap();
        assert_eq!(Day02::part1(&input).unwrap(), 6);
        assert_eq!(Day02::part2(&input).unwrap(), 31);
    }

    #[test]
    fn instruction_wrap() {
        let input = Day02::parse("vr").unwrap();
        assert_eq!(Day02::part1(&input).unwrap(), 6);
        assert_eq!(Day02::part2(&input).unwrap(), 11);
    }

    #[test]
    fn invalid_character() {
        let err = Day02::parse("bar").unwrap_err();

        assert!(
            err.to_string().contains("invalid"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn empty_input() {
        let err = Day02::parse("").unwrap_err();

        assert!(err.to_string().contains("empty"), "unexpected error: {err}");
    }

    #[test]
    fn only_whitespace() {
        let err = Day02::parse(" \n\t").unwrap_err();

        assert!(err.to_string().contains("empty"), "unexpected error: {err}");
    }

    #[test]
    fn wrap_around() {
        let input = Day02::parse("r").unwrap();
        assert_eq!(Day02::part1(&input).unwrap(), 6);
        assert_eq!(Day02::part2(&input).unwrap(), 6);
    }
}
