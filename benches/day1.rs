use criterion::{Criterion, criterion_group, criterion_main};

fn criterion_benchmark(c: &mut Criterion) {
    let input = std::fs::read_to_string("inputs/day_1.txt").unwrap();
    c.bench_function("day1_part1", |b| b.iter(|| aoc2026::run(1, 1, &input)));
    c.bench_function("day1_part2", |b| b.iter(|| aoc2026::run(1, 2, &input)));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
