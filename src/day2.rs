use std::collections::HashMap;

const RED: u8 = 0;
const ORANGE: u8 = 1;
const YELLOW: u8 = 2;
const GREEN: u8 = 3;
const BLUE: u8 = 4;
const VIOLET: u8 = 5;

pub fn part1(input: &str) -> u32 {
    let bytes = input.trim_ascii_end().as_bytes();
    let mut count = waypoint_to_waypoint_distance(0, waypoint_index_lut(bytes[0]));
    for [start, end] in bytes.array_windows() {
        let start = waypoint_index_lut(*start);
        let end = waypoint_index_lut(*end);
        let distance = waypoint_to_waypoint_distance(start, end);
        count += distance
    }
    count
}

pub fn part2(input: &str) -> u32 {
    let mut instructions =
        input
            .as_bytes()
            .trim_ascii_end()
            .iter()
            .fold(HashMap::with_capacity(6), |mut hm, byte| {
                let index = waypoint_index_lut(*byte);
                hm.entry(index).and_modify(|val| *val += 1u32).or_insert(1);
                hm
            });

    let mut previous = RED;
    let mut count = 0;

    while !instructions.is_empty() {
        let mut best = previous;
        let mut best_distance = 0;
        for key in instructions.keys() {
            let distance = waypoint_to_waypoint_distance(previous, *key);
            if distance > best_distance {
                best = *key;
                best_distance = distance
            }
        }

        let Some(instruction_count) = instructions.remove(&best) else {
            panic!("Logic Error: invalid best instruction");
        };
        count += best_distance + (instruction_count - 1) * 6;
        previous = best;
    }

    count
}

fn waypoint_index_lut(byte: u8) -> u8 {
    // roygbv
    match byte {
        b'r' => RED,
        b'o' => ORANGE,
        b'y' => YELLOW,
        b'g' => GREEN,
        b'b' => BLUE,
        b'v' => VIOLET,
        other => panic!("Invalid waypoint {other}"),
    }
}

fn waypoint_to_waypoint_distance(start: u8, end: u8) -> u32 {
    if end == start {
        6
    } else if end > start {
        u32::from(end - start)
    } else {
        u32::from((end + 6) - start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "roygbv";
    const INPUT2: &str = "vbgyor";
    const INPUT3: &str = "vvvvvv";
    const INPUT4: &str = "rybryb";
    const INPUT5: &str = "vrvbvg";
    const INPUT6: &str = "groovyyoyo";
    const INPUT7: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_test() {
        assert_eq!(part1(INPUT1), 11);
        assert_eq!(part1(INPUT2), 30);
        assert_eq!(part1(INPUT3), 35);
    }

    #[test]
    fn part2_test() {
        assert_eq!(part2(INPUT4), 32);
        assert_eq!(part2(INPUT5), 33);
        assert_eq!(part2(INPUT6), 55);
        assert_eq!(part2(INPUT7), 103);
    }
}
