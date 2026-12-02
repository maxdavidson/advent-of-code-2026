pub const fn part1(input: &str) -> usize {
  input.len()
}

pub const fn part2(input: &str) -> usize {
  input.len()
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT_TEST: &str = include_str!("input_test");
  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), 1);
    assert_eq!(part1(INPUT), 1);
  }

  #[test]
  fn part2_works() {
    assert_eq!(part2(INPUT_TEST), 1);
    assert_eq!(part2(INPUT), 1);
  }
}
