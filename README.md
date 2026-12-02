# Advent of Code 2026

A single Rust crate with one module per day. No puzzle solutions are included —
every day is a stub that reports "not implemented yet".

## Layout

```text
inputs/dayNN.txt       real inputs (gitignored, fetched with tools/fetch.sh)
inputs/samples/        puzzle examples (committed, used by tests)
src/main.rs            thin CLI: dispatch, timing, printing
src/lib.rs             day registry
src/solution.rs        Solution trait + generic runner
src/days/dayNN.rs      one day each
src/util/              helpers shared by 2+ days
tests/registry.rs      checks all 25 days are wired up
benches/days.rs        optional criterion benchmarks
```

## Getting your session token

Inputs are served only to a logged-in Advent of Code session:

1. Sign in at <https://adventofcode.com>.
2. Open your browser's developer tools.
3. Go to **Application → Storage → Cookies → `https://adventofcode.com`**
   (Firefox: **Storage → Cookies**).
4. Copy the value of the `session` cookie.
5. Put it in `.env` as `AOC_SESSION=...`, or export it in your shell.

Treat it like a password: it grants access to your account. `.env` is gitignored,
so never commit the real value or paste it into an issue.

## Commands

```bash
./tools/fetch.sh 1          # needs AOC_SESSION in the environment or .env
cargo test                  # sample tests are #[ignore]d until you fill a day in
cargo test day01 -- --ignored
cargo run -- 1              # both parts, with timings
cargo run -- 1 --part 2
cargo run -- 7 --input inputs/samples/day07.txt
cargo run -- --all
cargo bench
cargo clippy --all-targets -- -D warnings
```

## Starting a day

1. Paste the puzzle example into `inputs/samples/dayNN.txt`.
2. In `src/days/dayNN.rs`, pick a useful `Input` type and change `parse`.
3. Fill in `part1`, then `part2`.
4. Remove `#[ignore]` from that day's sample tests.

Real inputs are deliberately gitignored: they're account-specific and sharing
them is against Advent of Code's terms. Never commit `AOC_SESSION`.
