const PATTERN: &str = "roygbv";

fn dist(from: char, to: char) -> usize {
  if from == to {
    return PATTERN.len();
  }

  let from_index = PATTERN.find(from).unwrap();
  let to_index = PATTERN.find(to).unwrap();

  (PATTERN.len() + to_index - from_index) % PATTERN.len()
}

pub fn part1(input: &str) -> usize {
  let mut sum = 0;
  let mut from = 'r';

  for to in input.trim().chars() {
    sum += dist(from, to);
    from = to;
  }

  sum
}

pub fn part2(input: &str) -> usize {
  let mut colors: Vec<_> = input.trim().chars().collect();

  let mut sum = 0;

  for i in 0..colors.len() {
    if let Some((j, d)) = (i..colors.len())
      .map(|j| (j, dist(if i == 0 { 'r' } else { colors[i - 1] }, colors[j])))
      .max_by_key(|(_, d)| *d)
    {
      colors.swap(i, j);
      sum += d;
    }
  }

  sum
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1("obbvb"), 16);
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
    assert_eq!(part1(INPUT), 3600);
  }

  #[test]
  fn part2_works() {
    assert_eq!(part2("vrvbvg"), 33);
    assert_eq!(part2("groovyyoyo"), 55);
    assert_eq!(part2("roygbvroygbvroygbv"), 103);
    assert_eq!(part2(INPUT), 5911);
  }
}
