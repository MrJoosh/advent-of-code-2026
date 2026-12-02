# Advent of Code 2026
set shell := ["bash", "-euo", "pipefail", "-c"]

# List available recipes
default:
    @just --list

# Fetch the puzzle input for a day (1-25)
fetch day:
    ./tools/fetch.sh {{ day }}

# Run both parts for a day (1-25)
run day:
    cargo run -- {{ day }}

# Run a single part for a day: `just part 1 2`
part day part:
    cargo run -- {{ day }} --part {{ part }}

# Run a day against a specific input file
run-input day input:
    cargo run -- {{ day }} --input {{ input }}

# Run both parts in release mode
run-release day:
    cargo run --release -- {{ day }}

# Run every day that has an input file
all:
    cargo run -- --all

# Run all tests (day sample tests are ignored until implemented)
test:
    cargo test

# Run one day's sample tests, including the ignored ones
test-day day:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo test "day$(printf '%02d' "{{ day }}")" -- --ignored

# Format the code
fmt:
    cargo fmt --all

# Check formatting without changing files
fmt-check:
    cargo fmt --all -- --check

# Lint everything; warnings are errors
lint:
    cargo clippy --all-targets -- -D warnings

# Type-check all targets
check:
    cargo check --all-targets

# Run benchmarks
bench:
    cargo bench

# Remove build artefacts
clean:
    cargo clean

# Format check + lint + tests
ci: fmt-check lint test
