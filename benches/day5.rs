use criterion::{Criterion, criterion_group, criterion_main};

fn criterion_benchmark(c: &mut Criterion) {
    let input = std::fs::read_to_string("inputs/day_5.txt").unwrap();
    c.bench_function("day5_part1", |b| b.iter(|| aoc2026::run(5, 1, &input)));
    c.bench_function("day5_part2", |b| b.iter(|| aoc2026::run(5, 2, &input)));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
