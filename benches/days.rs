use std::hint::black_box;

use aoc2026::{days::day01::Day01, solution::Solution};
use criterion::{Criterion, criterion_group, criterion_main};

const SAMPLE: &str = include_str!("../inputs/samples/day01.txt");

fn parsing(c: &mut Criterion) {
    c.bench_function("day01/parse", |b| {
        b.iter(|| Day01::parse(black_box(SAMPLE)).unwrap())
    });
}

criterion_group!(benches, parsing);
criterion_main!(benches);
