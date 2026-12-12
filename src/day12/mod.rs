use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

type Cost = [[i64; 4]; 4];
type Rooms = Vec<(Vec<usize>, Vec<u8>)>;

const L: usize = 0;
const R: usize = 1;
const U: usize = 2;
const D: usize = 3;

const EXPANSIONS: usize = 8;

fn parse(input: &str) -> (HashMap<u8, usize>, Rooms, usize) {
  let mut index = HashMap::new();
  let mut rooms: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
  let mut w = 0;
  for chunk in input.split("Room ").skip(1) {
    let (header, body) = chunk.split_once('\n').unwrap();
    let (diagram, grid) = body.trim().split_once("\n\n").unwrap();
    w = diagram.lines().next().unwrap().len();
    index.insert(header.as_bytes()[1], rooms.len());
    rooms.push((
      diagram.lines().flat_map(str::bytes).collect(),
      grid.lines().flat_map(str::bytes).collect(),
    ));
  }
  let rooms = rooms
    .into_iter()
    .map(|(diagram, grid)| (diagram.iter().map(|&b| index[&b]).collect(), grid))
    .collect();
  (index, rooms, w)
}

const fn doors(w: usize) -> [(usize, usize); 4] {
  let m = (w - 1) / 2;
  [(m, 0), (m, w - 1), (0, m), (w - 1, m)]
}

const fn cell_step(i: usize, dir: usize, w: usize) -> Option<usize> {
  match dir {
    L if !i.is_multiple_of(w) => Some(i - 1),
    R if !(i + 1).is_multiple_of(w) => Some(i + 1),
    U if i >= w => Some(i - w),
    D if i + w < w * w => Some(i + w),
    _ => None,
  }
}

const fn door_step(cell: usize, door: usize, w: usize) -> Option<usize> {
  match door {
    L if !cell.is_multiple_of(w) => Some((cell - 1) * 4 + R),
    R if !(cell + 1).is_multiple_of(w) => Some((cell + 1) * 4 + L),
    U if cell >= w => Some((cell - w) * 4 + D),
    D if cell + w < w * w => Some((cell + w) * 4 + U),
    _ => None,
  }
}

fn bfs(grid: &[u8], w: usize, start: usize) -> Vec<i64> {
  let mut dist = vec![i64::MAX; w * w];
  let mut queue = vec![start];
  dist[start] = 0;
  let mut head = 0;
  while head < queue.len() {
    let i = queue[head];
    head += 1;
    for dir in 0..4 {
      if let Some(j) = cell_step(i, dir, w)
        && grid[j] == b'.'
        && dist[j] == i64::MAX
      {
        dist[j] = dist[i] + 1;
        queue.push(j);
      }
    }
  }
  dist
}

fn base(rooms: &[(Vec<usize>, Vec<u8>)], w: usize) -> Vec<Cost> {
  let doors = doors(w);
  rooms
    .iter()
    .map(|(_, grid)| {
      std::array::from_fn(|p| {
        let dist = bfs(grid, w, doors[p].0 * w + doors[p].1);
        std::array::from_fn(|q| dist[doors[q].0 * w + doors[q].1])
      })
    })
    .collect()
}

fn expand(
  cost: &[Cost],
  rooms: &[(Vec<usize>, Vec<u8>)],
  w: usize,
) -> Vec<Cost> {
  let doors = doors(w);
  rooms
    .iter()
    .map(|(diagram, _)| {
      std::array::from_fn(|p| {
        let mut dist = vec![i64::MAX; w * w * 4];
        let mut heap = BinaryHeap::new();
        let start = (doors[p].0 * w + doors[p].1) * 4 + p;
        dist[start] = 0;
        heap.push((Reverse(0), start));
        while let Some((Reverse(d), v)) = heap.pop() {
          if d > dist[v] {
            continue;
          }
          let cell = v / 4;
          let door = v % 4;
          for (q, &inner_cost) in cost[diagram[cell]][door].iter().enumerate() {
            if q != door && inner_cost != i64::MAX {
              let next = cell * 4 + q;
              let total = d + inner_cost;
              if dist[next] > total {
                dist[next] = total;
                heap.push((Reverse(total), next));
              }
            }
          }
          if let Some(next) = door_step(cell, door, w) {
            let step = d + 1;
            if dist[next] > step {
              dist[next] = step;
              heap.push((Reverse(step), next));
            }
          }
        }
        std::array::from_fn(|q| dist[(doors[q].0 * w + doors[q].1) * 4 + q])
      })
    })
    .collect()
}

pub fn part1(input: &str) -> i64 {
  let (index, rooms, w) = parse(input);
  let mut cost = base(&rooms, w);
  for _ in 0..=EXPANSIONS {
    cost = expand(&cost, &rooms, w);
  }
  cost[index[&b'T']][L][R]
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT_TEST: &str = include_str!("input_test");
  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), 19_472_200);
    assert_eq!(part1(INPUT), 907_931_040_455_146);
  }
}
