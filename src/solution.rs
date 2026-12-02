use std::fmt::Display;

use anyhow::Result;

/// Which half of a puzzle to run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Part {
    One,
    Two,
}

impl Part {
    pub fn label(self) -> &'static str {
        match self {
            Self::One => "part 1",
            Self::Two => "part 2",
        }
    }
}

/// Every day implements this trait once. Parsing happens a single time and
/// both parts borrow the same `Input`, so part 2 never re-reads raw text.
pub trait Solution {
    type Input;
    type Output: Display;

    fn parse(raw: &str) -> Result<Self::Input>;
    fn part1(input: &Self::Input) -> Result<Self::Output>;
    fn part2(input: &Self::Input) -> Result<Self::Output>;
}

/// Generic runner shared by the CLI, integration tests and benches.
pub fn run<S: Solution>(raw: &str, part: Part) -> Result<String> {
    let input = S::parse(raw)?;
    let answer = match part {
        Part::One => S::part1(&input)?,
        Part::Two => S::part2(&input)?,
    };
    Ok(answer.to_string())
}
