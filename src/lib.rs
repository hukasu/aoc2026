mod day1;

pub fn run(day: u32, part: u32) {
    if !(1..=2).contains(&part) {
        panic!("Part must be 1 or 2.");
    }

    let function: fn(&str) -> u32 = match (day, part) {
        (1, 1) => day1::part1,
        (1, 2) => day1::part2,
        (other, _) => panic!("Invalid day {other}"),
    };

    let Ok(input) = std::fs::read_to_string(format!("inputs/day_{day}.txt")) else {
        panic!("Failed to load input file")
    };

    let res = (function)(&input);

    println!("{res}");
}
