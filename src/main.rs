fn main() {
    let argv = std::env::args().collect::<Vec<_>>();
    let [_, day, part] = argv.as_slice() else {
        panic!("{} <day> <part>", argv[0]);
    };

    let Ok(day) = day.parse::<u32>() else {
        panic!("First argument must be an integer.");
    };
    let Ok(part) = part.parse::<u32>() else {
        panic!("Second argument must be an integer.");
    };

    let Ok(input) = std::fs::read_to_string(format!("inputs/day_{day}.txt")) else {
        panic!("Failed to load input file")
    };

    let res = aoc2026::run(day, part, &input);

    println!("{res}");
}
