use std::ops::{Add, Deref};

use crate::day5::button::Button;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Display(pub u32);

impl Deref for Display {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Add<Button> for Display {
    type Output = Display;

    fn add(self, rhs: Button) -> Self::Output {
        match rhs {
            Button::Append(digit) => {
                if self.0 == 0 {
                    Display(digit)
                } else {
                    Display(self.0 * 10 + digit)
                }
            }
            Button::Multiply(digit) => Display(self.0 * digit),
            Button::Divide(digit) => Display(self.0 / digit),
            Button::FindReplace(l, r) => {
                if l == 0 && self.0 == 0 {
                    Display(r)
                } else {
                    let mut new_display = Display(0);
                    for power in 0u32.. {
                        let modder = 10u32.pow(power + 1);
                        let divisor = 10u32.pow(power);
                        if divisor > self.0 {
                            break;
                        }

                        let trim_left = self.0 % modder;
                        let digit = trim_left / divisor;
                        if digit == l {
                            new_display.0 += r * divisor;
                        } else {
                            new_display.0 += digit * divisor;
                        }
                    }
                    new_display
                }
            }
            Button::ToOctal => {
                let mut new_display = Display(0);
                let mut running_display = self;

                for power in 0u32.. {
                    if running_display.0 == 0 {
                        break;
                    }
                    let multiplier = 10u32.pow(power);

                    let modulus = running_display.0 % 8;
                    running_display.0 /= 8;

                    new_display.0 += modulus * multiplier;
                }

                new_display
            }
            Button::Backspace => Display(self.0 / 10),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_test() {
        assert_eq!(Display(0) + Button::Append(3), Display(3));
        assert_eq!(Display(3) + Button::Append(3), Display(33));
        assert_eq!(Display(0) + Button::Multiply(11), Display(0));
        assert_eq!(Display(123) + Button::Multiply(11), Display(1353));
        assert_eq!(Display(118) + Button::Divide(7), Display(16));
        assert_eq!(Display(16) + Button::Divide(7), Display(2));
        assert_eq!(Display(101) + Button::FindReplace(1, 8), Display(808));
        assert_eq!(Display(0) + Button::FindReplace(0, 8), Display(8));
        assert_eq!(Display(123) + Button::ToOctal, Display(173));
        assert_eq!(Display(173) + Button::ToOctal, Display(255));
        assert_eq!(Display(26) + Button::Backspace, Display(2));
        assert_eq!(Display(2) + Button::Backspace, Display(0));
        assert_eq!(Display(0) + Button::Backspace, Display(0));
    }
}
