fn parse_input(input: &str) -> (&str, usize, usize) {
  let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
  let seed = values.next().unwrap();
  let start = values.next().unwrap().parse().unwrap();
  let length = values.next().unwrap().parse().unwrap();
  (seed, start, length)
}

fn grow(seed: &str, length: usize) -> String {
  let mut string = seed.to_string();
  let mut n = 1;
  while string.len() < length {
    let take: String = string[n - 1..2 * n - 1].chars().rev().collect();
    string.push_str(&take);
    n += 1;
  }
  string
}

const fn char_at(p: usize, seed: &str) -> char {
  let bytes = seed.as_bytes();
  let size = bytes.len();
  let mut p = p;
  loop {
    if p < size {
      return bytes[p] as char;
    }

    let d = p - size;
    let mut hi = 1;
    while hi * (hi + 1) / 2 <= d {
      hi *= 2;
    }
    let mut lo = 1;
    while lo + 1 < hi {
      let mid = lo + (hi - lo) / 2;
      if mid * (mid + 1) / 2 <= d {
        lo = mid;
      } else {
        hi = mid;
      }
    }

    p = 2 * hi - 2 - (p - size - (hi - 1) * hi / 2);
  }
}

pub fn part1(input: &str) -> String {
  let (seed, start, length) = parse_input(input);
  grow(seed, start + length - 1)[start - 1..start - 1 + length].to_string()
}

pub fn part2(input: &str) -> String {
  let (seed, start, length) = parse_input(input);
  (start + 100_000_000_000_000 - 1..start + 100_000_000_000_000 - 1 + length)
    .map(|p| char_at(p, seed))
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT_TEST: &str = include_str!("input_test");
  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), "dceacbed");
    assert_eq!(part1(INPUT), "mfbscpmknbskmfbs");
  }

  #[test]
  fn part2_works() {
    assert_eq!(part2(INPUT_TEST), "edebcaac");
    assert_eq!(part2(INPUT), "kcpmmksbnkcpbfmb");
  }

  #[test]
  fn tracing_matches_simulation() {
    for input in [INPUT_TEST, INPUT] {
      let (seed, start, length) = parse_input(input);
      let string = grow(seed, start + length - 1);
      assert!(
        string
          .chars()
          .enumerate()
          .all(|(i, c)| c == char_at(i, seed))
      );
    }
  }
}
