const UNREADABLE: u8 = b'?';

pub fn part1(input: &str) -> u32 {
    input.lines().map(best_instruction_set).sum()
}

pub fn part2(input: &str) -> u32 {
    let single_line = input
        .as_bytes()
        .iter()
        .filter(|byte| **byte != b'\n')
        .copied()
        .collect::<Vec<_>>();
    let single_line = String::from_utf8_lossy(single_line.as_slice());
    best_instruction_set(&single_line)
}

fn best_instruction_set(line: &str) -> u32 {
    let bytes = line.as_bytes();
    for len in 1..bytes.len() {
        let mut slice = bytes[0..len].to_vec();
        let mut index = 0;
        if bytes.iter().all(|l| {
            let r = &mut slice[index];
            index = (index + 1) % len;
            match (*l, *r) {
                (UNREADABLE, _) => true,
                (_, UNREADABLE) => {
                    *r = *l;
                    true
                }
                (l, r) => l == r,
            }
        }) {
            return u32::try_from(len).unwrap();
        }
    }
    u32::try_from(bytes.len()).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;
    const INPUT2: &str = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#;

    #[test]
    fn part1_test() {
        assert_eq!(best_instruction_set("rgbrgbrgbr"), 3);
        assert_eq!(best_instruction_set("?rv"), 2);
        assert_eq!(best_instruction_set("o??v???y"), 5);
        assert_eq!(best_instruction_set("??bg?v??"), 4);
        assert_eq!(best_instruction_set("??b?????"), 1);
        assert_eq!(best_instruction_set("???"), 1);
        assert_eq!(part1(INPUT1), 16);
    }

    #[test]
    fn part2_test() {
        assert_eq!(part2(INPUT2), 16);
    }
}
