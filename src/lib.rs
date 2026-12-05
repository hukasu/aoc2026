mod day1;
mod day2;
mod day3;
mod day4;
mod day5;

pub fn run(day: u32, part: u32, input: &str) -> u32 {
    if !(1..=2).contains(&part) {
        panic!("Part must be 1 or 2.");
    }

    let function: fn(&str) -> u32 = match (day, part) {
        (1, 1) => day1::part1,
        (1, 2) => day1::part2,
        (2, 1) => day2::part1,
        (2, 2) => day2::part2,
        (3, 1) => day3::part1,
        (3, 2) => day3::part2,
        (4, 1) => day4::part1,
        (4, 2) => day4::part2,
        (5, 1) => day5::part1,
        (5, 2) => day5::part2,
        (other, _) => panic!("Invalid day {other}"),
    };

    (function)(input)
}
