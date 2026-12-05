#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    FindReplace(u32, u32),
    ToOctal,
    Backspace,
}

pub fn parse(input: &str) -> Vec<Button> {
    input
        .trim_ascii()
        .split(' ')
        .map(|slice| match slice.as_bytes() {
            [b'[', digit, b']'] => Button::Append(u32::from(digit - b'0')),
            [b'[', b'*', digit, b']'] => Button::Multiply(u32::from(digit - b'0')),
            [b'[', b'/', digit, b']'] => Button::Divide(u32::from(digit - b'0')),
            [b'[', l, b'-', b'>', r, b']'] => {
                Button::FindReplace(u32::from(l - b'0'), u32::from(r - b'0'))
            }
            [b'[', b'o', b'c', b't', b']'] => Button::ToOctal,
            [b'[', b'b', b'k', b's', b'p', b']'] => Button::Backspace,
            _ => panic!("Can't parse button {slice}."),
        })
        .collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn parse_test() {
        assert_eq!(
            &parse(INPUT),
            &[
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::FindReplace(1, 9),
                Button::ToOctal,
                Button::Backspace
            ]
        );
    }
}
