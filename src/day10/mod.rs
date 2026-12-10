use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

fn parse_region(region: &str) -> (Vec<u8>, usize) {
  let cols = region.lines().next().unwrap().len();
  (region.lines().flat_map(str::bytes).collect(), cols)
}

fn positions(tiles: &[u8], tile: u8) -> Vec<usize> {
  tiles
    .iter()
    .enumerate()
    .filter(|&(_, &b)| b == tile)
    .map(|(i, _)| i)
    .collect()
}

const fn step(i: usize, dir: usize, cols: usize, size: usize) -> Option<usize> {
  match dir {
    0 if i >= cols => Some(i - cols),
    1 if i + cols < size => Some(i + cols),
    2 if !i.is_multiple_of(cols) => Some(i - 1),
    3 if !(i + 1).is_multiple_of(cols) => Some(i + 1),
    _ => None,
  }
}

fn advance(tiles: &[u8], cols: usize, p: usize, dir: usize) -> usize {
  step(p, dir, cols, tiles.len())
    .filter(|&j| tiles[j] != b'#')
    .unwrap_or(p)
}

fn bfs(tiles: &[u8], cols: usize, starts: Vec<usize>) -> Vec<usize> {
  let mut dist = vec![usize::MAX; tiles.len()];
  let mut queue = starts;
  for &s in &queue {
    dist[s] = 0;
  }
  let mut head = 0;
  while head < queue.len() {
    let i = queue[head];
    head += 1;
    for dir in 0..4 {
      if let Some(j) = step(i, dir, cols, tiles.len())
        && tiles[j] != b'#'
        && dist[j] == usize::MAX
      {
        dist[j] = dist[i] + 1;
        queue.push(j);
      }
    }
  }
  dist
}

fn costs(region: &str) -> Vec<Vec<usize>> {
  let (tiles, cols) = parse_region(region);
  let robots = positions(&tiles, b'@');
  let dists: Vec<Vec<usize>> = positions(&tiles, b'S')
    .iter()
    .map(|&s| bfs(&tiles, cols, vec![s]))
    .collect();
  robots
    .iter()
    .map(|&r| dists.iter().map(|d| d[r]).collect())
    .collect()
}

fn assign(cost: &[Vec<usize>]) -> usize {
  let n = cost.len();
  let mut dp = vec![usize::MAX; 1 << n];
  dp[0] = 0;
  for mask in 0..1 << n {
    if dp[mask] == usize::MAX {
      continue;
    }
    let i = mask.count_ones() as usize;
    if i == n {
      continue;
    }
    for (j, &c) in cost[i].iter().enumerate() {
      if mask & (1 << j) != 0 || c == usize::MAX {
        continue;
      }
      let next = mask | (1 << j);
      dp[next] = dp[next].min(dp[mask] + c);
    }
  }
  dp[(1 << n) - 1]
}

fn broadcast(region: &str) -> usize {
  let (tiles, cols) = parse_region(region);
  let robots = positions(&tiles, b'@');
  let dist = bfs(&tiles, cols, positions(&tiles, b'S'));
  let h = |state: &[usize]| state.iter().map(|&p| dist[p]).max().unwrap();
  let mut seen = HashSet::new();
  let mut heap = BinaryHeap::new();
  heap.push((Reverse(h(&robots)), 0, robots));
  while let Some((Reverse(f), g, state)) = heap.pop() {
    if f == g {
      return g;
    }
    if seen.contains(&state) {
      continue;
    }
    for dir in 0..4 {
      let mut next: Vec<_> = state
        .iter()
        .map(|&p| advance(&tiles, cols, p, dir))
        .collect();
      next.sort_unstable();
      if !seen.contains(&next) {
        heap.push((Reverse(g + 1 + h(&next)), g + 1, next));
      }
    }
    seen.insert(state);
  }
  unreachable!()
}

pub fn part1(input: &str) -> usize {
  input
    .trim()
    .split("\n\n")
    .map(|region| assign(&costs(region)))
    .product()
}

pub fn part2(input: &str) -> usize {
  input.trim().split("\n\n").map(broadcast).product()
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT_TEST: &str = include_str!("input_test");
  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), 48_384);
    assert_eq!(part1(INPUT), 39_009_484_800);
  }

  #[test]
  fn part2_works() {
    assert_eq!(part2(INPUT_TEST), 11_424);
    assert_eq!(part2(INPUT), 805_711_872);
  }
}
