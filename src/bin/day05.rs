use std::{
    collections::{HashSet, VecDeque},
    fs,
    iter::repeat_n,
    str::FromStr,
};

use itertools::Itertools;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Button {
    Digit(usize),
    Add(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

struct Microwave(usize);

impl Microwave {
    const MAX_DIGITS: u32 = 4;
    const MAX_VALUE: usize = 10_usize.pow(Self::MAX_DIGITS) - 1;

    fn press(&mut self, button: Button) {
        match button {
            Button::Digit(n) => self.0 = self.0 * 10 + n,
            Button::Add(n) => self.0 += n,
            Button::Multiply(n) => self.0 *= n,
            Button::Divide(n) => self.0 /= n,
            Button::Replace(from, to) => {
                self.0 = self
                    .0
                    .to_string()
                    .replace(&from.to_string(), &to.to_string())
                    .parse::<usize>()
                    .unwrap()
            }
            Button::Octal => {
                self.0 = format!("{:o}", self.0)
                    .parse()
                    .expect("octal digits are valid decimal digits")
            }
            Button::Backspace => self.0 /= 10,
        }
    }

    fn run(&mut self, sequence: &[Button]) -> usize {
        for &button in sequence {
            self.press(button);
        }
        self.0
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some(inner) = s.strip_circumfix("[", "]") else {
            return Err(format!("the button {s} should be enclosed in [brackets]"));
        };

        let number = |text: &str| {
            text.parse::<usize>()
                .map_err(|e| format!("invalid number in {s}: {e}"))
        };

        if let Some(n) = inner.strip_prefix('+') {
            return number(n).map(Self::Add);
        }
        if let Some(n) = inner.strip_prefix('*') {
            return number(n).map(Self::Multiply);
        }
        if let Some(n) = inner.strip_prefix('/') {
            return number(n).map(Self::Divide);
        }
        if let Some((from, to)) = inner.split_once("->") {
            return Ok(Self::Replace(number(from)?, number(to)?));
        }

        match inner {
            "bksp" => Ok(Self::Backspace),
            "oct" => Ok(Self::Octal),
            _ if inner.len() == 1 => number(inner).map(Self::Digit),
            _ => Err(format!("unknown button: {s}")),
        }
    }
}

fn solve_p1(buttons: &[Button]) -> usize {
    repeat_n(buttons.iter().copied(), 3)
        .multi_cartesian_product()
        .map(|sequence| Microwave(0).run(&sequence))
        .unique()
        .sum()
}

fn solve_p2(buttons: &[Button]) -> usize {
    let start = [0];
    let mut queue = VecDeque::from(start);
    let mut visited = HashSet::from(start);

    while let Some(value) = queue.pop_front() {
        for &button in buttons {
            let next = Microwave(value).run(&[button]);
            if next <= Microwave::MAX_VALUE && visited.insert(next) {
                queue.push_back(next);
            }
        }
    }
    visited.into_iter().sum()
}

fn main() {
    let input = fs::read_to_string("./inputs/day05.txt").unwrap();

    let buttons: Vec<_> = input
        .split_whitespace()
        .map(|button| button.parse::<Button>().unwrap())
        .collect();

    let result_p1 = solve_p1(&buttons);
    let result_p2 = solve_p2(&buttons);

    println!("Part 1: {result_p1}");
    println!("Part 2: {result_p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_BUTTONS: [Button; 6] = [
        Button::Digit(9),
        Button::Multiply(9),
        Button::Divide(2),
        Button::Replace(1, 9),
        Button::Octal,
        Button::Backspace,
    ];

    #[test]
    fn p1_soluces() {
        assert_eq!(solve_p1(&EXAMPLE_BUTTONS), 4268);
    }

    #[test]
    fn p2_soluces() {
        assert_eq!(solve_p2(&EXAMPLE_BUTTONS), 35332647);
    }

    #[test]
    fn str_to_button_parse() {
        assert_eq!(
            "scrouch".parse::<Button>(),
            Err("the button scrouch should be enclosed in [brackets]".to_string())
        );

        assert_eq!(
            "[42]".parse::<Button>(),
            Err("unknown button: [42]".to_string())
        );

        assert_eq!(
            "[x]".parse::<Button>(),
            Err("invalid number in [x]: invalid digit found in string".to_string())
        );

        assert_eq!("[0]".parse::<Button>(), Ok(Button::Digit(0)));
        assert_eq!("[+1]".parse::<Button>(), Ok(Button::Add(1)));
        assert_eq!("[*2]".parse::<Button>(), Ok(Button::Multiply(2)));
        assert_eq!("[/4]".parse::<Button>(), Ok(Button::Divide(4)));
        assert_eq!("[6->7]".parse::<Button>(), Ok(Button::Replace(6, 7)));
        assert_eq!("[oct]".parse::<Button>(), Ok(Button::Octal));
        assert_eq!("[bksp]".parse::<Button>(), Ok(Button::Backspace));
    }

    #[test]
    fn microwave_button_press() {
        let mut microwave = Microwave(0);

        microwave.press(Button::Digit(0));
        assert_eq!(microwave.0, 0);

        microwave.press(Button::Add(1));
        assert_eq!(microwave.0, 1);

        microwave.press(Button::Multiply(42));
        assert_eq!(microwave.0, 42);

        microwave.press(Button::Divide(2));
        assert_eq!(microwave.0, 21);

        microwave.press(Button::Replace(2, 1));
        assert_eq!(microwave.0, 11);

        microwave.press(Button::Octal);
        assert_eq!(microwave.0, 13);

        microwave.press(Button::Backspace);
        assert_eq!(microwave.0, 1);
    }
}
