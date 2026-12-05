use std::ops::{Add, Deref};

use crate::day5::{button::Button, display::Display};

const DISPLAY_MAX: u32 = 9999;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SafeDisplay(Display);

impl Deref for SafeDisplay {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Add<Button> for SafeDisplay {
    type Output = SafeDisplay;

    fn add(self, rhs: Button) -> Self::Output {
        let new_safe_display = SafeDisplay(self.0 + rhs);

        if *new_safe_display > DISPLAY_MAX {
            self
        } else {
            new_safe_display
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_test() {
        assert_eq!(
            SafeDisplay(Display(0)) + Button::Append(3),
            SafeDisplay(Display(3))
        );
        assert_eq!(
            SafeDisplay(Display(3)) + Button::Append(3),
            SafeDisplay(Display(33))
        );
        assert_eq!(
            SafeDisplay(Display(0)) + Button::Multiply(11),
            SafeDisplay(Display(0))
        );
        assert_eq!(
            SafeDisplay(Display(123)) + Button::Multiply(11),
            SafeDisplay(Display(1353))
        );
        assert_eq!(
            SafeDisplay(Display(118)) + Button::Divide(7),
            SafeDisplay(Display(16))
        );
        assert_eq!(
            SafeDisplay(Display(16)) + Button::Divide(7),
            SafeDisplay(Display(2))
        );
        assert_eq!(
            SafeDisplay(Display(101)) + Button::FindReplace(1, 8),
            SafeDisplay(Display(808))
        );
        assert_eq!(
            SafeDisplay(Display(0)) + Button::FindReplace(0, 8),
            SafeDisplay(Display(8))
        );
        assert_eq!(
            SafeDisplay(Display(123)) + Button::ToOctal,
            SafeDisplay(Display(173))
        );
        assert_eq!(
            SafeDisplay(Display(173)) + Button::ToOctal,
            SafeDisplay(Display(255))
        );
        assert_eq!(
            SafeDisplay(Display(26)) + Button::Backspace,
            SafeDisplay(Display(2))
        );
        assert_eq!(
            SafeDisplay(Display(2)) + Button::Backspace,
            SafeDisplay(Display(0))
        );
        assert_eq!(
            SafeDisplay(Display(0)) + Button::Backspace,
            SafeDisplay(Display(0))
        );

        assert_eq!(
            SafeDisplay(Display(4096)) + Button::Multiply(2),
            SafeDisplay(Display(8192))
        );
        assert_eq!(
            SafeDisplay(Display(8192)) + Button::Multiply(2),
            SafeDisplay(Display(8192))
        );
    }
}
