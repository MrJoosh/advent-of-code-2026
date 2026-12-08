use anyhow::{Result, bail};

use crate::solution::Solution;

/// Day 04: Perilous Pier
pub struct Day04;
const SYMBOLS: [char; 7] = ['r', 'o', 'y', 'g', 'b', 'v', '?'];

impl Solution for Day04 {
    type Input = Vec<String>;
    type Output = usize;

    fn parse(raw: &str) -> Result<Self::Input> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            bail!("input is empty");
        }
        let input_lines: Vec<_> = trimmed.lines().map(|l| l.trim().to_owned()).collect();

        for line in &input_lines {
            if line.is_empty() {
                bail!("empty line in input");
            }
            for c in line.chars() {
                if !SYMBOLS.contains(&c) {
                    bail!("invalid symbol {c:?}");
                }
            }
        }
        Ok(input_lines)
    }

    fn part1(input: &Self::Input) -> Result<Self::Output> {
        let mut total_instructions = 0;
        for barcode in input {
            total_instructions += calculate_instructions(barcode);
        }
        Ok(total_instructions)
    }

    fn part2(input: &Self::Input) -> Result<Self::Output> {
        let joined = input.join("");
        Ok(calculate_instructions(&joined))
    }
}

fn calculate_instructions(barcode: &str) -> usize {
    let mut known_positions: Vec<(char, usize)> = vec![];

    // Get a vector of all of the known values and their indices
    for (i, c) in barcode.chars().enumerate() {
        if c != '?' {
            known_positions.push((c, i));
        }
    }

    // If there are no known parts (e.g. all ?) then pattern is 1 char
    if known_positions.is_empty() {
        return 1;
    }

    // Calculate the distances between each known character
    let mut distances: Vec<usize> = vec![];
    for part in known_positions.iter() {
        for other in known_positions.iter() {
            if other.0 == part.0 {
                continue;
            };
            distances.push(part.1.abs_diff(other.1))
        }
    }

    // If distances is empty, then all parts were the same, therefore smallest pattern is 1 char
    if distances.is_empty() {
        return 1;
    }

    // Sort and dedup the distances to work out the smallest non-dividing number
    distances.sort();
    distances.dedup();

    for length in 1..barcode.chars().count() {
        if !distances.iter().any(|d| d % length == 0) {
            return length;
        }
    }
    barcode.chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/samples/day04.txt");

    #[test]
    fn part1_sample() {
        let input = Day04::parse(SAMPLE).unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 16);
    }

    #[test]
    fn part2_sample() {
        let input = Day04::parse(SAMPLE).unwrap();
        assert_eq!(Day04::part2(&input).unwrap(), 29);
    }

    #[test]
    fn sample_line_1() {
        let input = Day04::parse("rgbrgbrgbr").unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 3);
    }

    #[test]
    fn sample_line_2() {
        let input = Day04::parse("?rv").unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 2);
    }

    #[test]
    fn sample_line_3() {
        let input = Day04::parse("o??v???y").unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 5);
    }

    #[test]
    fn sample_line_4() {
        let input = Day04::parse("??bg?v??").unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 4);
    }

    #[test]
    fn sample_line_5() {
        let input = Day04::parse("??b?????").unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 1);
    }

    #[test]
    fn sample_line_6() {
        let input = Day04::parse("???").unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 1);
    }

    #[test]
    fn empty_input() {
        let err = Day04::parse("").unwrap_err();
        assert!(err.to_string().contains("empty"));
    }

    #[test]
    fn empty_lines_in_input() {
        let err = Day04::parse("rbg??\n\nrgbrgbr").unwrap_err();
        assert!(err.to_string().contains("empty line"));
    }

    #[test]
    fn invalid_chars_in_input() {
        let err = Day04::parse("rgbrgbrgb\nrgbrgbrg@").unwrap_err();
        assert!(err.to_string().contains("invalid symbol"));
    }

    #[test]
    fn guard_same_residue_bucket() {
        let input = Day04::parse("r?b").unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 3);
        assert_eq!(Day04::part2(&input).unwrap(), 3);
    }

    #[test]
    fn same_colour_gap_ignored() {
        let input = Day04::parse("b?b").unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 1);
        assert_eq!(Day04::part2(&input).unwrap(), 1);
    }

    #[test]
    fn same_colour_bigger_gap_ignored() {
        let input = Day04::parse("r??r??").unwrap();
        assert_eq!(Day04::part1(&input).unwrap(), 1);
        assert_eq!(Day04::part2(&input).unwrap(), 1);
    }
}
