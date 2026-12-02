use std::collections::hash_map::{Entry, HashMap};

pub fn part1(input: &str) -> usize {
  let ids = input.lines().map(|line| line.parse::<usize>().unwrap());

  let mut counts = [0_u8; 1000];

  for id in ids {
    counts[id] += 1;
  }

  let mut sorted_ids: Vec<_> = (0..counts.len()).collect();

  sorted_ids.sort_unstable_by_key(|a| std::cmp::Reverse(counts[*a]));
  sorted_ids.into_iter().take(3).product()
}

pub fn part2(input: &str) -> usize {
  let ids = input.lines().map(|line| line.parse().unwrap());

  let mut counts: HashMap<usize, u8> = HashMap::new();

  for id in ids {
    match counts.entry(id) {
      Entry::Occupied(mut occupied_entry) => {
        *occupied_entry.get_mut() += 1;
      }
      Entry::Vacant(vacant_entry) => {
        vacant_entry.insert(1);
      }
    }
  }

  let mut sorted_ids: Vec<_> = counts.keys().copied().collect();

  sorted_ids.sort_unstable_by_key(|a| counts[a]);
  sorted_ids.into_iter().take(3).product()
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT_TEST: &str = include_str!("input_test");
  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), 186_276);
    assert_eq!(part1(INPUT), 392_977_760);
  }

  #[test]
  fn part2_works() {
    assert_eq!(part2(INPUT_TEST), 193_050);
    assert_eq!(part2(INPUT), 93_999_312);
  }
}
