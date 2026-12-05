use std::{
    collections::{HashSet, VecDeque},
    fmt::Debug,
    hash::Hash,
    ops::{Add, Deref},
};

use crate::day5::{button::Button, display::Display, safe_display::SafeDisplay};

mod button;
mod display;
mod safe_display;

pub fn part1(input: &str) -> u32 {
    let buttons = button::parse(input);

    let displays = all_displays::<3, Display>(&buttons);

    displays.iter().map(Deref::deref).sum()
}

pub fn part2(input: &str) -> u32 {
    let buttons = button::parse(input);

    let displays = all_displays::<{ usize::MAX }, SafeDisplay>(&buttons);

    displays.iter().map(Deref::deref).sum()
}

fn all_displays<
    const MAX_DEPTH: usize,
    T: Debug + Default + Copy + Eq + Hash + Add<Button, Output = T>,
>(
    buttons: &[Button],
) -> HashSet<T> {
    let mut queue = VecDeque::new();
    queue.push_back((T::default(), 0));

    let mut displays = HashSet::new();

    while let Some((head, depth)) = queue.pop_front() {
        if displays.contains(&head) {
            continue;
        }
        displays.insert(head);

        if depth == MAX_DEPTH {
            continue;
        }

        for button in buttons {
            queue.push_back((head + *button, depth + 1));
        }
    }

    displays
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_test() {
        assert_eq!(part1(INPUT), 4268);
    }

    #[test]
    fn part2_test() {
        assert_eq!(part2(INPUT), 35332647);
    }
}
