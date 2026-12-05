mod day1;
mod day2;

pub fn run(day: u32, part: u32, input: &str) -> u32 {
    if !(1..=2).contains(&part) {
        panic!("Part must be 1 or 2.");
    }

    let function: fn(&str) -> u32 = match (day, part) {
        (1, 1) => day1::part1,
        (1, 2) => day1::part2,
        (2, 1) => day2::part1,
        (2, 2) => day2::part2,
        (other, _) => panic!("Invalid day {other}"),
    };

    (function)(input)
}
