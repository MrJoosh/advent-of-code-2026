//! Library half of the AoC runner. Keeping solutions in a library means the
//! CLI, tests and benches can all share them.

pub mod days;
pub mod solution;
pub mod util;

use anyhow::{Result, bail};

use crate::solution::{Part, run as run_solution};

/// Deliberately explicit registry: no macros or link-time magic. Adding a day
/// means editing exactly one line here.
pub fn run(day: u8, part: Part, raw: &str) -> Result<String> {
    match day {
        1 => run_solution::<days::day01::Day01>(raw, part),
        2 => run_solution::<days::day02::Day02>(raw, part),
        3 => run_solution::<days::day03::Day03>(raw, part),
        4 => run_solution::<days::day04::Day04>(raw, part),
        5 => run_solution::<days::day05::Day05>(raw, part),
        6 => run_solution::<days::day06::Day06>(raw, part),
        7 => run_solution::<days::day07::Day07>(raw, part),
        8 => run_solution::<days::day08::Day08>(raw, part),
        9 => run_solution::<days::day09::Day09>(raw, part),
        10 => run_solution::<days::day10::Day10>(raw, part),
        11 => run_solution::<days::day11::Day11>(raw, part),
        12 => run_solution::<days::day12::Day12>(raw, part),
        13 => run_solution::<days::day13::Day13>(raw, part),
        14 => run_solution::<days::day14::Day14>(raw, part),
        15 => run_solution::<days::day15::Day15>(raw, part),
        16 => run_solution::<days::day16::Day16>(raw, part),
        17 => run_solution::<days::day17::Day17>(raw, part),
        18 => run_solution::<days::day18::Day18>(raw, part),
        19 => run_solution::<days::day19::Day19>(raw, part),
        20 => run_solution::<days::day20::Day20>(raw, part),
        21 => run_solution::<days::day21::Day21>(raw, part),
        22 => run_solution::<days::day22::Day22>(raw, part),
        23 => run_solution::<days::day23::Day23>(raw, part),
        24 => run_solution::<days::day24::Day24>(raw, part),
        25 => run_solution::<days::day25::Day25>(raw, part),
        _ => bail!("no solution for day {day}"),
    }
}
