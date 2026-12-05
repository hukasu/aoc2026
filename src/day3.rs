pub fn part1(input: &str) -> u32 {
    let row_len = input.lines().next().unwrap().len();
    let grid = input
        .bytes()
        .filter_map(|byte| match byte {
            b'.' => Some(0u8),
            b'#' => Some(1u8),
            b'\n' => None,
            _ => panic!("Invalid character in input"),
        })
        .collect::<Vec<_>>();
    assert_eq!(grid.len() % row_len, 0, "Malformed grid");
    let col_len = grid.len() / row_len;

    let mut squares = 0;

    for x_start in 0..(row_len - 1) {
        for y_start in 0..(col_len - 1) {
            let max_dt = (row_len - x_start).min(col_len - y_start);
            for dt in 1..max_dt {
                assert!(x_start + dt < row_len);
                assert!(y_start + dt < col_len);
                let tl = grid[x_start + y_start * row_len] == 1;
                let tr = grid[(x_start + dt) + y_start * row_len] == 1;
                let bl = grid[x_start + (y_start + dt) * row_len] == 1;
                let br = grid[(x_start + dt) + (y_start + dt) * row_len] == 1;
                if tl && tr && bl && br {
                    squares += 1;
                }
            }
        }
    }

    squares
}

pub fn part2(input: &str) -> u32 {
    let row_len = input.lines().next().unwrap().len();
    let grid = input
        .bytes()
        .filter_map(|byte| match byte {
            b'.' => Some(0u8),
            b'#' => Some(1u8),
            b'\n' => None,
            _ => panic!("Invalid character in input"),
        })
        .collect::<Vec<_>>();
    assert_eq!(grid.len() % row_len, 0, "Malformed grid");
    let col_len = grid.len() / row_len;

    let mut squares = 0;

    for x_start in 0..(row_len - 1) {
        for y_start in 0..(col_len - 1) {
            let max_dt = (row_len - x_start).min(col_len - y_start);
            for dt in 1..max_dt {
                assert!(x_start + dt < row_len);
                assert!(y_start + dt < col_len);
                for shift in 0..dt {
                    let tl = grid[(x_start + shift) + y_start * row_len] == 1;
                    let tr = grid[(x_start + dt) + (y_start + shift) * row_len] == 1;
                    let bl = grid[x_start + (y_start + dt - shift) * row_len] == 1;
                    let br = grid[(x_start + dt - shift) + (y_start + dt) * row_len] == 1;
                    if tl && tr && bl && br {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"#...#
.....
.....
.....
#...#"#;
    const INPUT2: &str = r#".#..#
.....
.....
.#..#
....."#;
    const INPUT3: &str = r#".....
.....
.##..
.##..
....."#;
    const INPUT4: &str = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;
    const INPUT5: &str = r#"#..#
.##.
.##.
#..#
"#;
    const INPUT6: &str = r#"#...#
.....
..#.#
.....
#.#.#"#;
    const INPUT7: &str = r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#;
    const INPUT8: &str = r#".##..
.##.#
.....
#.##.
..##."#;
    const INPUT9: &str = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;
    const INPUT10: &str = r#"#####
#####
#####
#####
#####
"#;
    const INPUT11: &str = r#".#...
....#
.....
#....
...#."#;
    const INPUT12: &str = r#"..#..
.....
#...#
.....
..#.."#;
    const INPUT13: &str = r#"....#..
.......
#......
.......
......#
.......
..#....
"#;
    const INPUT14: &str = r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#;
    const INPUT15: &str = r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#;
    const INPUT16: &str = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;
    const INPUT17: &str = r#"#######
#######
#######
#######
#######
#######
#######
"#;

    #[test]
    fn part1_test() {
        assert_eq!(part1(INPUT1), 1);
        assert_eq!(part1(INPUT2), 1);
        assert_eq!(part1(INPUT3), 1);
        assert_eq!(part1(INPUT4), 1);
        assert_eq!(part1(INPUT5), 2);
        assert_eq!(part1(INPUT6), 2);
        assert_eq!(part1(INPUT7), 2);
        assert_eq!(part1(INPUT8), 2);
        assert_eq!(part1(INPUT9), 5);
        assert_eq!(part1(INPUT10), 30);
    }

    #[test]
    fn part2_test() {
        assert_eq!(part2(INPUT11), 1);
        assert_eq!(part2(INPUT12), 1);
        assert_eq!(part2(INPUT13), 1);
        assert_eq!(part2(INPUT14), 6);
        assert_eq!(part2(INPUT15), 6);
        assert_eq!(part2(INPUT16), 5);
        assert_eq!(part2(INPUT17), 196);
    }
}
