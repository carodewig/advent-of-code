//! Rhythmic Factory

use common::read_input_as_string;
use std::collections::{HashMap, HashSet};
use std::num::ParseIntError;

#[derive(Debug)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, current_value: usize) -> usize {
        match self {
            Self::Append(a) => current_value * 10 + a,
            Self::Multiply(a) => current_value * a,
            Self::Divide(a) => current_value.div_euclid(*a),
            Self::Replace(a, b) => current_value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{:o}", current_value).parse().unwrap(),
            Self::Backspace => current_value.div_euclid(10),
        }
    }
}

enum ParseError {
    MissingBracket,
    CannotParseAsInteger,
    Unmatchable,
}

impl From<ParseIntError> for ParseError {
    fn from(_: ParseIntError) -> Self {
        Self::CannotParseAsInteger
    }
}

impl TryFrom<&str> for Button {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let inner = value
            .strip_prefix('[')
            .ok_or(ParseError::MissingBracket)?
            .strip_suffix(']')
            .ok_or(ParseError::MissingBracket)?;

        if inner.len() == 1 {
            Ok(Self::Append(inner.parse()?))
        } else if let Some(mult) = inner.strip_prefix('*') {
            Ok(Self::Multiply(mult.parse()?))
        } else if let Some(div) = inner.strip_prefix('/') {
            Ok(Self::Divide(div.parse()?))
        } else if inner == "oct" {
            Ok(Self::Octal)
        } else if inner == "bksp" {
            Ok(Self::Backspace)
        } else if inner.contains("->") {
            let elems: Vec<&str> = inner.split("->").collect();
            if elems.len() != 2 {
                Err(ParseError::Unmatchable)
            } else {
                Ok(Self::Replace(elems[0].parse()?, elems[1].parse()?))
            }
        } else {
            Err(ParseError::Unmatchable)
        }
    }
}

fn parse_buttons(buttons: &str) -> Vec<Button> {
    buttons
        .split_whitespace()
        .filter_map(|b| Button::try_from(b).ok())
        .collect()
}

fn discover_reachable_part1(
    value: usize,
    buttons: &[Button],
    reachable: &mut HashMap<usize, usize>,
    remaining_presses: usize,
) {
    // if we've already explored this path with more presses than are currently available, we can
    // return early
    if let Some(explored_presses) = reachable.get(&value) {
        if remaining_presses <= *explored_presses {
            return;
        }
    }

    // update reachable state with the value
    let entry = reachable.entry(value).or_default();
    *entry = (*entry).max(remaining_presses);

    // bail if there's nothing left for us to do
    if remaining_presses == 0 {
        return;
    }

    // explore everywhere we can go from here
    for button in buttons {
        discover_reachable_part1(
            button.press(value),
            buttons,
            reachable,
            remaining_presses - 1,
        );
    }
}

fn part1(buttons: &[Button]) -> usize {
    let mut reachable = HashMap::default();
    discover_reachable_part1(0, buttons, &mut reachable, 3);
    reachable.keys().sum()
}

fn discover_reachable_part2(value: usize, buttons: &[Button], reachable: &mut HashSet<usize>) {
    // return early if we've exceeded the screen size
    if value >= 10000 {
        return;
    }

    // return early if we've already explored this path
    if reachable.contains(&value) {
        return;
    }

    // add current value now to prevent infinite recursion
    reachable.insert(value);

    // then explore all reachable values from here
    for button in buttons {
        discover_reachable_part2(button.press(value), buttons, reachable);
    }
}

fn part2(buttons: &[Button]) -> usize {
    let mut reachable = HashSet::default();
    discover_reachable_part2(0, buttons, &mut reachable);
    reachable.into_iter().sum()
}

fn main() {
    let buttons = parse_buttons(&read_input_as_string(2026, 5).unwrap());
    println!("part 1: {}", part1(&buttons));
    println!("part 2: {}", part2(&buttons));
}

#[cfg(test)]
mod tests {
    use super::{parse_buttons, part1, part2};

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse_buttons(SAMPLE)), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse_buttons(SAMPLE)), 35332647);
    }
}
