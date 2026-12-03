use anyhow::{Result, bail};

use crate::solution::Solution;

/// Day 3: Foggy Forest
pub struct Day03;

impl Solution for Day03 {
    type Input = Vec<Vec<char>>;
    type Output = usize;

    fn parse(raw: &str) -> Result<Self::Input> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            bail!("input is empty")
        }
        let grid: Vec<Vec<char>> = trimmed
            .lines()
            .map(|l| {
                l.trim()
                    .chars()
                    .map(|c| match c {
                        '#' | '.' => Ok(c),
                        other => bail!("invalid character in input: {other:?}"),
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;
        for row in grid.iter() {
            if row.len() != grid[0].len() {
                bail!("grid rows have inconsistent length")
            }
        }
        Ok(grid)
    }

    fn part1(input: &Self::Input) -> Result<Self::Output> {
        let height = input.len();
        let width = input[0].len();
        let mut squares = 0;
        for (y, row) in input.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                if *cell != '#' {
                    continue;
                }
                // Travel diagonal testing for tree (e.g. x and y + 1 each time)
                let mut offset: usize = 1;
                loop {
                    let br_x = x + offset;
                    let br_y = y + offset;

                    if br_x >= width || br_y >= height {
                        break;
                    }

                    if input[br_y][br_x] == '#'
                        && is_axis_aligned_square(input, Point { x, y }, Point { x: br_x, y: br_y })
                    {
                        squares += 1;
                    }
                    offset += 1;
                }
            }
        }
        Ok(squares)
    }

    fn part2(_input: &Self::Input) -> Result<Self::Output> {
        bail!("day 03 part 2 is not implemented yet")
    }
}

fn is_axis_aligned_square(grid: &[Vec<char>], tl_pos: Point, br_pos: Point) -> bool {
    // Grid is (y,x)
    // Check bottom left, then top right
    grid[br_pos.y][tl_pos.x] == '#' && grid[tl_pos.y][br_pos.x] == '#'
}
#[derive(Clone, Copy, Debug)]
struct Point {
    x: usize,
    y: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/samples/day03.txt");

    #[test]
    fn part1_sample() {
        let input = Day03::parse(SAMPLE).unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 1);
    }

    #[test]
    #[ignore = "implement day 03 before running this"]
    fn part2_sample() {
        let input = Day03::parse(SAMPLE).unwrap();
        assert_eq!(Day03::part2(&input).unwrap(), 0);
    }

    #[test]
    fn part1_multi_square_sample() {
        let input = Day03::parse("#...#\n.....\n..#.#\n.....\n#.#.#").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 2);
    }

    #[test]
    fn part1_full_grid_sample() {
        let input = Day03::parse("#####\n#####\n#####\n#####\n#####").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 30);
    }

    #[test]
    fn short_row_in_grid() {
        let err = Day03::parse("#.#\n#\n#.#").unwrap_err();
        assert!(err.to_string().contains("inconsistent length"))
    }

    #[test]
    fn empty_whitespace_input_grid() {
        let err = Day03::parse(" \n\t").unwrap_err();
        assert!(err.to_string().contains("empty"))
    }

    #[test]
    fn invalid_characters_in_input() {
        let err = Day03::parse("#x#\n###\n###").unwrap_err();
        assert!(err.to_string().contains("invalid character"))
    }

    #[test]
    fn no_valid_squares() {
        let input = Day03::parse("#.##.\n.#.#.\n##..#\n#.#.#\n##...").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 0);
    }

    #[test]
    fn one_small_square() {
        let input = Day03::parse("##\n##").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 1);
    }

    #[test]
    fn single_character_grid() {
        let input = Day03::parse("#").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 0);
    }

    #[test]
    fn rectangular_grid_is_accepted() {
        let input = Day03::parse("###\n##.").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 1);
    }
}
