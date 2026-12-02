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

    aoc2026::run(day, part);
}
