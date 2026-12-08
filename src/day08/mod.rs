fn parse_input(input: &str) -> (&str, usize, usize) {
  let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
  let seed = values.next().unwrap();
  let start = values.next().unwrap().parse().unwrap();
  let length = values.next().unwrap().parse().unwrap();
  (seed, start, length)
}

pub fn part1(input: &str) -> String {
  let (seed, start, length) = parse_input(input);
  let mut string = seed.to_string();
  let mut n = 1;
  while string.len() < start + length - 1 {
    let take: String = string[n - 1..2 * n - 1].chars().rev().collect();
    string.push_str(&take);
    n += 1;
  }
  string[start - 1..start - 1 + length].to_string()
}

pub fn part2(input: &str) -> String {
  let (seed, start, length) = parse_input(input);
  let chars: Vec<char> = seed.chars().collect();
  let size = chars.len();
  let mut password = String::new();

  for offset in 0..length {
    let mut p = start + 100_000_000_000_000 - 1 + offset;
    loop {
      if p < size {
        password.push(chars[p]);
        break;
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

  password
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
}
