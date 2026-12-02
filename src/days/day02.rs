use anyhow::Result;

use crate::solution::Solution;

/// Day 02 scaffold. Replace the types and bodies when you start the puzzle.
pub struct Day02;

impl Solution for Day02 {
    type Input = String;
    type Output = u64;

    fn parse(raw: &str) -> Result<Self::Input> {
        Ok(raw.trim().to_owned())
    }

    fn part1(input: &Self::Input) -> Result<Self::Output> {
        let pattern = "roygbv";
        let mut curr: usize = 0;
        let mut total: u64 = 0;
        for s in input.split("") {
            if s == "" {
                continue;
            }
            let new = pattern.find(s).unwrap();
            let mut steps: i64 = new as i64 - curr as i64;
            if new <= curr {
                steps += 6;
            }
            total += steps as u64;
            curr = new;
        }
        Ok(total)
    }

    fn part2(input: &Self::Input) -> Result<Self::Output> {
        // let input = "groovyyoyo";
        let prog: Vec<&str> = input.split("").collect();
        let mut as_nums = prog
            .iter()
            .map(|x| {
                if x == &"r" {
                    6
                } else if x == &"o" {
                    1
                } else if x == &"y" {
                    2
                } else if x == &"g" {
                    3
                } else if x == &"b" {
                    4
                } else if x == &"v" {
                    5
                } else {
                    7
                }
            })
            .collect::<Vec<i32>>();
        as_nums.sort_unstable_by(|a, b| b.cmp(a));
        let ordered = as_nums
            .iter()
            .map(|x| {
                if x == &6 {
                    "r"
                } else if x == &1 {
                    "o"
                } else if x == &2 {
                    "y"
                } else if x == &3 {
                    "g"
                } else if x == &4 {
                    "b"
                } else if x == &5 {
                    "v"
                } else {
                    ""
                }
            })
            .collect::<Vec<&str>>()
            .join("");
        // println!("{}", ordered);
        Day02::part1(&ordered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/samples/day02.txt");

    #[test]
    #[ignore = "implement day 02 before running this"]
    fn part1_sample() {
        let input = Day02::parse(SAMPLE).unwrap();
        assert_eq!(Day02::part1(&input).unwrap(), 0);
    }

    #[test]
    #[ignore = "implement day 02 before running this"]
    fn part2_sample() {
        let input = Day02::parse(SAMPLE).unwrap();
        assert_eq!(Day02::part2(&input).unwrap(), 0);
    }
}
