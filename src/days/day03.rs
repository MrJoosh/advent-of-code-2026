use std::collections::HashSet;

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

    fn part2(input: &Self::Input) -> Result<Self::Output> {
        let height = input.len();
        let width = input[0].len();
        let mut seen: HashSet<[Point; 4]> = HashSet::new();

        for y in 0..height {
            for x in 0..width {
                if input[y][x] != '#' {
                    continue;
                }
                let p1 = Point { x, y };

                // Try all possible v = (dx, dy) != (0,0) from p1
                for dy in -(y as i32)..(height as i32 - y as i32) {
                    for dx in -(x as i32)..(width as i32 - x as i32) {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let v = (dx, dy);

                        // Two 90 degree rotations of v: (-dy, dx) and (dy, -dx)
                        for w in [(-dy, dx), (dy, -dx)] {
                            // p2 = p1 +v, p4 = p1 + w, p3 = p1 + v + w
                            let p2x = x as i32 + v.0;
                            let p2y = y as i32 + v.1;
                            let p4x = x as i32 + w.0;
                            let p4y = y as i32 + w.1;
                            let p3x = x as i32 + v.0 + w.0;
                            let p3y = y as i32 + v.1 + w.1;

                            // Check bounds
                            if p2x < 0 || p2y < 0 || p2x >= width as i32 || p2y >= height as i32 {
                                continue;
                            }
                            if p3x < 0 || p3y < 0 || p3x >= width as i32 || p3y >= height as i32 {
                                continue;
                            }
                            if p4x < 0 || p4y < 0 || p4x >= width as i32 || p4y >= height as i32 {
                                continue;
                            }

                            let p2 = Point {
                                x: p2x as usize,
                                y: p2y as usize,
                            };
                            let p3 = Point {
                                x: p3x as usize,
                                y: p3y as usize,
                            };
                            let p4 = Point {
                                x: p4x as usize,
                                y: p4y as usize,
                            };

                            if input[p2.y][p2.x] == '#'
                                && input[p3.y][p3.x] == '#'
                                && input[p4.y][p4.x] == '#'
                            {
                                seen.insert(square_key(p1, p2, p3, p4));
                            }
                        }
                    }
                }
            }
        }

        Ok(seen.len())
    }
}

fn is_axis_aligned_square(grid: &[Vec<char>], tl_pos: Point, br_pos: Point) -> bool {
    // Grid is (y,x)
    // Check bottom left, then top right
    grid[br_pos.y][tl_pos.x] == '#' && grid[tl_pos.y][br_pos.x] == '#'
}

fn square_key(p1: Point, p2: Point, p3: Point, p4: Point) -> [Point; 4] {
    let mut pts = [p1, p2, p3, p4];
    pts.sort_by_key(|p| (p.x, p.y));
    pts
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    fn part2_sample() {
        let input = Day03::parse(SAMPLE).unwrap();
        assert_eq!(Day03::part2(&input).unwrap(), 5);
    }

    #[test]
    fn multi_square_sample() {
        let input = Day03::parse("#...#\n.....\n..#.#\n.....\n#.#.#").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 2);
        assert_eq!(Day03::part2(&input).unwrap(), 2);
    }

    #[test]
    fn full_grid_sample() {
        let input = Day03::parse("#####\n#####\n#####\n#####\n#####").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 30);
        assert_eq!(Day03::part2(&input).unwrap(), 50);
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
    fn no_valid_axis_aligned_squares() {
        let input = Day03::parse("#.##.\n.#.#.\n##..#\n#.#.#\n##...").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 0);
        assert_eq!(Day03::part2(&input).unwrap(), 2);
    }

    #[test]
    fn one_small_square() {
        let input = Day03::parse("##\n##").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 1);
        assert_eq!(Day03::part2(&input).unwrap(), 1);
    }

    #[test]
    fn single_character_grid() {
        let input = Day03::parse("#").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 0);
        assert_eq!(Day03::part2(&input).unwrap(), 0);
    }

    #[test]
    fn rectangular_grid_is_accepted() {
        let input = Day03::parse("###\n##.").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 1);
        assert_eq!(Day03::part2(&input).unwrap(), 1);
    }

    #[test]
    fn simple_diamond() {
        let input = Day03::parse(".#.\n#.#\n.#.").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 0);
        assert_eq!(Day03::part2(&input).unwrap(), 1);
    }

    #[test]
    fn large_diamond() {
        let input = Day03::parse("..#..\n.#.#.\n#...#\n.#.#.\n..#..").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 1);
        assert_eq!(Day03::part2(&input).unwrap(), 2);
    }

    #[test]
    fn all_dots() {
        let input = Day03::parse(".....\n.....\n.....\n.....\n.....").unwrap();
        assert_eq!(Day03::part1(&input).unwrap(), 0);
        assert_eq!(Day03::part2(&input).unwrap(), 0);
    }
}
