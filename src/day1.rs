use std::cmp::Reverse;

pub fn part1(input: &str) -> u32 {
    let mut counter = vec![0; 1000];

    for line in input.lines() {
        let Ok(id) = line.parse::<usize>() else {
            panic!("Could not parse id.");
        };

        counter[id] += 1;
    }

    let mut ids = (0u32..1000).collect::<Vec<_>>();

    ids.sort_by_cached_key(|i| Reverse(counter[*i as usize]));
    let [a, b, c, ..] = ids.as_slice() else {
        unreachable!();
    };

    a * b * c
}

pub fn part2(input: &str) -> u32 {
    let mut counter = vec![0; 1000];

    for line in input.lines() {
        let Ok(id) = line.parse::<usize>() else {
            panic!("Could not parse id.");
        };

        counter[id] += 1;
    }

    let mut ids = (0u32..1000).collect::<Vec<_>>();

    ids.sort_by_cached_key(|i| counter[*i as usize]);

    ids.iter()
        .filter(|id| counter[**id as usize] != 0)
        .take(3)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn part1_test() {
        assert_eq!(part1(INPUT), 186276);
    }

    #[test]
    fn part2_test() {
        assert_eq!(part2(INPUT), 193050);
    }
}
