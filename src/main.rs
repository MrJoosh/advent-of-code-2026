use std::{env, fs, path::PathBuf, time::Instant};

use anyhow::{Context, Result, bail};
use aoc2026::{run, solution::Part};

const USAGE: &str = "\
Usage:
  cargo run -- <day> [--part 1|2] [--input PATH]
  cargo run -- --all

Examples:
  cargo run -- 1
  cargo run -- 1 --part 2
  cargo run -- 7 --input inputs/samples/day07.txt
  cargo run -- --all
";

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return Ok(());
    }

    if args.iter().any(|a| a == "--all") {
        return run_all();
    }

    let day: u8 = args[0]
        .parse()
        .context("day must be a number from 1 to 25")?;
    if !(1..=25).contains(&day) {
        bail!("day must be between 1 and 25");
    }

    let raw = fs::read_to_string(input_path(&args, day)?)
        .with_context(|| format!("could not read input for day {day:02}"))?;

    match parse_part(&args)? {
        Some(part) => run_day(day, part, &raw),
        None => {
            run_day(day, Part::One, &raw)?;
            run_day(day, Part::Two, &raw)
        }
    }
}

fn run_day(day: u8, part: Part, raw: &str) -> Result<()> {
    let started = Instant::now();
    let answer = run(day, part, raw).with_context(|| format!("day {day:02} {}", part.label()))?;
    println!(
        "day {day:02} {} -> {answer}  ({:?})",
        part.label(),
        started.elapsed()
    );
    Ok(())
}

fn run_all() -> Result<()> {
    for day in 1..=25u8 {
        let path = PathBuf::from(format!("inputs/day{day:02}.txt"));
        let Ok(raw) = fs::read_to_string(&path) else {
            eprintln!("skipping day {day:02}: {} is missing", path.display());
            continue;
        };
        run_day(day, Part::One, &raw)?;
        run_day(day, Part::Two, &raw)?;
    }
    Ok(())
}

fn parse_part(args: &[String]) -> Result<Option<Part>> {
    let Some(index) = args.iter().position(|a| a == "--part") else {
        return Ok(None);
    };
    let value = args
        .get(index + 1)
        .context("--part needs a value (1 or 2)")?;
    match value.as_str() {
        "1" => Ok(Some(Part::One)),
        "2" => Ok(Some(Part::Two)),
        _ => bail!("--part must be 1 or 2"),
    }
}

fn input_path(args: &[String], day: u8) -> Result<PathBuf> {
    if let Some(index) = args.iter().position(|a| a == "--input") {
        let value = args.get(index + 1).context("--input needs a path")?;
        return Ok(PathBuf::from(value));
    }
    Ok(PathBuf::from(format!("inputs/day{day:02}.txt")))
}
