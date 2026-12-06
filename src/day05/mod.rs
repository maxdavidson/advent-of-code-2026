use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy)]
enum Button {
  Append(u32),
  Multiply(u32),
  Divide(u32),
  Replace(u32, u32),
  Octal,
  Backspace,
}

fn parse_buttons(mut input: &str) -> impl Iterator<Item = Button> {
  std::iter::from_fn(move || {
    let start = input.find('[')?;
    input = &input[start + 1..];
    let end = input.find(']')?;
    let (s, rest) = input.split_at(end);
    input = rest;

    if s == "oct" {
      Some(Button::Octal)
    } else if s == "bksp" {
      Some(Button::Backspace)
    } else if let Some(s) = s.strip_prefix('*') {
      Some(Button::Multiply(s.parse().unwrap()))
    } else if let Some(s) = s.strip_prefix('/') {
      Some(Button::Divide(s.parse().unwrap()))
    } else if let Some((a, b)) = s.split_once("->") {
      Some(Button::Replace(a.parse().unwrap(), b.parse().unwrap()))
    } else {
      Some(Button::Append(s.parse().unwrap()))
    }
  })
}

impl Button {
  fn apply(&self, val: u32) -> u32 {
    let next_val = match self {
      Self::Append(x) => val * 10 + x,
      Self::Backspace => val / 10,
      Self::Multiply(x) => val * x,
      Self::Divide(x) => val / x,
      Self::Octal => format!("{val:o}").parse().unwrap(),
      Self::Replace(a, b) => val
        .to_string()
        .replace(&a.to_string(), &b.to_string())
        .parse()
        .unwrap(),
    };

    if next_val > 9999 { val } else { next_val }
  }
}

pub fn part1(input: &str) -> u32 {
  let buttons = parse_buttons(input).collect::<Vec<_>>();

  let mut seen = HashSet::from([0]);
  let mut queue = VecDeque::from([(0, 0)]);

  while let Some((val, presses)) = queue.pop_front() {
    if presses == 3 {
      continue;
    }
    for b in &buttons {
      let next_val = b.apply(val);
      if seen.insert(next_val) {
        queue.push_back((next_val, presses + 1));
      }
    }
  }

  seen.iter().sum()
}

pub fn part2(input: &str) -> u32 {
  let buttons = parse_buttons(input).collect::<Vec<_>>();

  let mut seen = HashSet::from([0]);
  let mut queue = VecDeque::from([0]);

  while let Some(val) = queue.pop_front() {
    for b in &buttons {
      let next_val = b.apply(val);
      if seen.insert(next_val) {
        queue.push_back(next_val);
      }
    }
  }

  seen.iter().sum()
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT: &str = include_str!("input");
  const INPUT_TEST: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), 4268);
    assert_eq!(part1(INPUT), 20_445);
  }

  #[test]
  fn part2_works() {
    assert_eq!(part2(INPUT_TEST), 35_332_647);
    assert_eq!(part2(INPUT), 40_091_834);
  }
}
