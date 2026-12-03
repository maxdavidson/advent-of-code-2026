pub fn part1(input: &str) -> usize {
  let map: Vec<_> = input.chars().filter(|c| !c.is_whitespace()).collect();
  let map_size = map.len().isqrt();

  let mut sum = 0;

  for x in 0..map_size - 1 {
    for y in 0..map_size - 1 {
      for s in 1..(map_size - x).min(map_size - y) {
        if map[x + y * map_size] == '#'
          && map[x + s + y * map_size] == '#'
          && map[x + (y + s) * map_size] == '#'
          && map[x + s + (y + s) * map_size] == '#'
        {
          sum += 1;
        }
      }
    }
  }

  sum
}

pub fn part2(input: &str) -> usize {
  let map: Vec<_> = input.chars().filter(|c| !c.is_whitespace()).collect();
  let map_size = map.len().isqrt();

  let mut sum = 0;

  for x in 0..map_size - 1 {
    for y in 0..map_size - 1 {
      for s in 1..(map_size - x).min(map_size - y) {
        for d in 0..s {
          if map[x + d + y * map_size] == '#'
            && map[x + s + (y + d) * map_size] == '#'
            && map[x + (y + s - d) * map_size] == '#'
            && map[x + s - d + (y + s) * map_size] == '#'
          {
            sum += 1;
          }
        }
      }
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
    assert_eq!(part1(INPUT), 408);
  }

  #[test]
  fn part2_works() {
    assert_eq!(part2(INPUT), 2529);
  }
}
