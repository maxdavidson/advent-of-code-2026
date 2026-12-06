use std::collections::{BTreeMap, BTreeSet};

use crate::utils::linalg::{Matrix, Vector};

type NodeID = u32;

fn parse_input(
  input: &str,
) -> impl Iterator<Item = (NodeID, impl Iterator<Item = NodeID>)> {
  input.lines().filter_map(|line| {
    let (src, dst) = line.split_once('-')?;
    Some((
      src.parse().unwrap(),
      dst.split(',').map(|s| s.parse().unwrap()),
    ))
  })
}

type Graph = BTreeMap<NodeID, BTreeSet<NodeID>>;
type Grid = Vec<Option<NodeID>>;

fn find_solution(graph: &Graph, grid: &mut Grid) -> bool {
  let Some(pos) = grid.iter().position(Option::is_none) else {
    return true;
  };

  let prev_val = grid[pos];

  let grid_len = grid.len().isqrt();

  let x = pos % grid_len;
  let y = pos / grid_len;

  let x_edge_count = if x == 0 || x == grid_len - 1 { 1 } else { 2 };
  let y_edge_count = if y == 0 || y == grid_len - 1 { 1 } else { 2 };
  let edge_count = x_edge_count + y_edge_count;

  for (k, v) in graph {
    if !grid.contains(&Some(*k))
      && v.len() == edge_count
      && (x == 0 || v.contains(&grid[(x - 1) + y * grid_len].unwrap()))
      && (y == 0 || v.contains(&grid[x + (y - 1) * grid_len].unwrap()))
    {
      grid[pos] = Some(*k);
      if find_solution(graph, grid) {
        return true;
      }
    }
  }

  grid[pos] = prev_val;

  false
}

fn create_graph(input: &str) -> Graph {
  let mut graph = Graph::new();

  for (src, dsts) in parse_input(input) {
    for dst in dsts {
      graph.entry(src).or_default().insert(dst);
      graph.entry(dst).or_default().insert(src);
    }
  }

  graph
}

pub fn part1(input: &str) -> NodeID {
  let graph = create_graph(input);

  let mut grid = vec![None; graph.len()];

  find_solution(&graph, &mut grid);

  grid[grid.len() / 2].unwrap()
}

type Coord = [i64; 2];

pub fn part2(input: &str, id: NodeID, coords: &[Coord]) -> Coord {
  let graph = create_graph(input);

  let mut grid = vec![None; graph.len()];

  find_solution(&graph, &mut grid);

  let grid_len = grid.len().isqrt();

  let grid_pos = |light: NodeID| -> Vector<i64, 2> {
    let pos = grid.iter().position(|&v| v == Some(light)).unwrap();
    ([pos % grid_len, pos / grid_len].map(|x| x.try_into().unwrap())).into()
  };

  let [p1, p2, p3] = [1, 2, 3].map(grid_pos);
  let [c1, c2, c3] = std::array::from_fn(|i| Vector::from(coords[i]));

  let p = Matrix::from_columns([p2 - p1, p3 - p1]);
  let c = Matrix::from_columns([c2 - c1, c3 - c1]);
  let r = c * p.adjugate() / p.det();
  assert_eq!(r * p, c, "anchors don't fit a grid symmetry");

  (r * (grid_pos(id) - p1) + c1).into()
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT_TEST: &str = include_str!("input_test");
  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), 6);
    assert_eq!(part1(INPUT), 551);
  }

  #[test]
  fn part2_works() {
    assert_eq!(
      part2(INPUT_TEST, 7, &[[11, 20], [10, 22], [12, 20]]),
      [12, 22]
    );

    assert_eq!(
      part2(INPUT, 2026, &[[47, 30], [29, 59], [56, 35]]),
      [41, 53]
    );
  }
}
