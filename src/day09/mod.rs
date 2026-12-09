fn parse_input(input: &str) -> Vec<Vec<char>> {
  input.lines().map(|line| line.chars().collect()).collect()
}

const fn mask(shape: char) -> u8 {
  match shape {
    '|' => 0b0011,
    '-' => 0b1100,
    'F' => 0b1010,
    '7' => 0b0110,
    'L' => 0b1001,
    'J' => 0b0101,
    _ => 0,
  }
}

const fn base_time(shape: char) -> usize {
  match shape {
    '|' => 2,
    '-' => 3,
    'F' => 5,
    '7' => 7,
    'L' => 11,
    'J' => 13,
    _ => 0,
  }
}

fn deduce(grid: &mut [Vec<char>]) {
  let rows = grid.len();
  let cols = grid[0].len();
  let directions: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
  let bits: [u8; 4] = [1, 2, 4, 8];

  loop {
    let mut changed = false;
    for r in 0..rows {
      for c in 0..cols {
        if grid[r][c] != '.' {
          continue;
        }

        let mut allowed = 0;
        let mut required = 0;
        for (i, &(dr, dc)) in directions.iter().enumerate() {
          let Some(rr) = r.checked_add_signed(dr) else {
            continue;
          };
          let Some(cc) = c.checked_add_signed(dc) else {
            continue;
          };
          if rr >= rows || cc >= cols {
            continue;
          }

          let neighbor = grid[rr][cc];
          if neighbor == '#' {
            continue;
          }
          let m = mask(neighbor);
          if m != 0 {
            if m & bits[i ^ 1] != 0 {
              required |= bits[i];
            }
          } else {
            allowed |= bits[i];
          }
        }

        let permit = allowed | required;
        let candidates: Vec<char> = "|-F7LJ"
          .chars()
          .filter(|&shape| {
            let m = mask(shape);
            (m | permit) == permit && m & required == required
          })
          .collect();
        if candidates.len() == 1 {
          grid[r][c] = candidates[0];
          changed = true;
        }
      }
    }
    if !changed {
      break;
    }
  }
}

pub fn part1(input: &str) -> usize {
  let mut grid = parse_input(input);
  deduce(&mut grid);
  grid
    .iter()
    .enumerate()
    .flat_map(|(r, row)| {
      row
        .iter()
        .enumerate()
        .map(move |(c, &shape)| base_time(shape) * (1 + r + 1000 * c))
    })
    .sum()
}

const SHAPES: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

const fn shape_bit(shape: char) -> u8 {
  match shape {
    '|' => 1,
    '-' => 2,
    'F' => 4,
    '7' => 8,
    'L' => 16,
    'J' => 32,
    _ => 0,
  }
}

const fn shapes_with(dir: usize) -> u8 {
  let mut m = 0;
  let mut i = 0;
  while i < SHAPES.len() {
    if mask(SHAPES[i]) & (1 << dir) != 0 {
      m |= shape_bit(SHAPES[i]);
    }
    i += 1;
  }
  m
}

fn candidates(tiles: &[char], cols: usize, i: usize) -> u8 {
  let rows = tiles.len() / cols;
  let r = i / cols;
  let c = i % cols;
  let directions: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
  let bits: [u8; 4] = [1, 2, 4, 8];

  let mut allowed = 0;
  let mut required = 0;
  for (dir, &(dr, dc)) in directions.iter().enumerate() {
    let Some(rr) = r.checked_add_signed(dr) else {
      continue;
    };
    let Some(cc) = c.checked_add_signed(dc) else {
      continue;
    };
    if rr >= rows || cc >= cols {
      continue;
    }

    let neighbor = tiles[rr * cols + cc];
    if neighbor == '#' {
      continue;
    }
    let m = mask(neighbor);
    if m != 0 {
      if m & bits[dir ^ 1] != 0 {
        required |= bits[dir];
      }
    } else {
      allowed |= bits[dir];
    }
  }

  let permit = allowed | required;
  let mut domain = 0;
  for shape in SHAPES {
    let m = mask(shape);
    if (m | permit) == permit && m & required == required {
      domain |= shape_bit(shape);
    }
  }
  domain
}

enum Trail {
  Assign {
    i: usize,
    domain: u8,
  },
  Domain {
    i: usize,
    domain: u8,
  },
  End {
    root: usize,
    delta: i32,
  },
  Union {
    child: usize,
    parent: usize,
    size: usize,
    ends: i32,
  },
}

struct Solver {
  cols: usize,
  tiles: Vec<char>,
  domain: Vec<u8>,
  total_tiles: usize,
  parent: Vec<usize>,
  size: Vec<usize>,
  ends: Vec<i32>,
  trail: Vec<Trail>,
  found: Option<usize>,
}

impl Solver {
  fn new(tiles: &[char], cols: usize) -> Self {
    let mut domain = vec![0; tiles.len()];
    let mut total_tiles = 0;
    for (i, &shape) in tiles.iter().enumerate() {
      if shape != '#' {
        total_tiles += 1;
      }
      if shape == '.' {
        domain[i] = candidates(tiles, cols, i);
      }
    }
    Self {
      cols,
      tiles: tiles.to_vec(),
      domain,
      total_tiles,
      parent: (0..tiles.len()).collect(),
      size: vec![1; tiles.len()],
      ends: vec![0; tiles.len()],
      trail: Vec::new(),
      found: None,
    }
  }

  const fn at(&self, i: usize, dir: usize) -> Option<usize> {
    match dir {
      0 if i >= self.cols => Some(i - self.cols),
      1 if i + self.cols < self.tiles.len() => Some(i + self.cols),
      2 if !i.is_multiple_of(self.cols) => Some(i - 1),
      3 if !(i + 1).is_multiple_of(self.cols) => Some(i + 1),
      _ => None,
    }
  }

  fn root(&self, i: usize) -> usize {
    let mut i = i;
    while self.parent[i] != i {
      i = self.parent[i];
    }
    i
  }

  fn union(&mut self, a: usize, b: usize) {
    let mut ra = self.root(a);
    let mut rb = self.root(b);
    if ra == rb {
      return;
    }
    if self.size[ra] < self.size[rb] {
      std::mem::swap(&mut ra, &mut rb);
    }
    self.trail.push(Trail::Union {
      child: rb,
      parent: ra,
      size: self.size[ra],
      ends: self.ends[ra],
    });
    self.parent[rb] = ra;
    self.size[ra] += self.size[rb];
    self.ends[ra] += self.ends[rb];
  }

  fn link(&mut self) {
    for i in 0..self.tiles.len() {
      let m = mask(self.tiles[i]);
      if m == 0 {
        continue;
      }
      for dir in 0..4 {
        let Some(j) = self.at(i, dir) else {
          continue;
        };
        if m & (1 << dir) != 0 && mask(self.tiles[j]) != 0 {
          self.union(i, j);
        }
      }
    }
    for i in 0..self.tiles.len() {
      let m = mask(self.tiles[i]);
      if m == 0 {
        continue;
      }
      for dir in 0..4 {
        let Some(j) = self.at(i, dir) else {
          continue;
        };
        if m & (1 << dir) != 0 && self.tiles[j] == '.' {
          let rt = self.root(i);
          self.ends[rt] += 1;
        }
      }
    }
  }

  fn assign(&mut self, i: usize, si: usize, queue: &mut Vec<usize>) -> bool {
    let m = mask(SHAPES[si]);
    self.trail.push(Trail::Assign {
      i,
      domain: self.domain[i],
    });
    self.tiles[i] = SHAPES[si];
    self.domain[i] = 0;
    for dir in 0..4 {
      let Some(j) = self.at(i, dir) else {
        continue;
      };
      let points = m & (1 << dir) != 0;
      match self.tiles[j] {
        '#' => {
          if points {
            return false;
          }
        }
        '.' => {
          let keep = if points {
            shapes_with(dir ^ 1)
          } else {
            !shapes_with(dir ^ 1)
          };
          let nd = self.domain[j] & keep;
          if nd == 0 {
            return false;
          }
          if nd != self.domain[j] {
            self.trail.push(Trail::Domain {
              i: j,
              domain: self.domain[j],
            });
            self.domain[j] = nd;
            queue.push(j);
          }
          if points {
            let rt = self.root(i);
            self.trail.push(Trail::End { root: rt, delta: 1 });
            self.ends[rt] += 1;
          }
        }
        _ => {
          let back = mask(self.tiles[j]) & (1 << (dir ^ 1)) != 0;
          if back != points {
            return false;
          }
          if points {
            let rj = self.root(j);
            self.trail.push(Trail::End {
              root: rj,
              delta: -1,
            });
            self.ends[rj] -= 1;
            self.union(i, j);
          }
        }
      }
    }
    true
  }

  fn filter(&mut self, i: usize, queue: &mut Vec<usize>) -> bool {
    for dir in 0..4 {
      let Some(j) = self.at(i, dir) else {
        continue;
      };
      if self.tiles[j] != '.' {
        continue;
      }
      let can_i = (0..SHAPES.len()).any(|si| {
        self.domain[i] & shape_bit(SHAPES[si]) != 0
          && mask(SHAPES[si]) & (1 << dir) != 0
      });
      if !can_i {
        let nd = self.domain[j] & !shapes_with(dir ^ 1);
        if nd == 0 {
          return false;
        }
        if nd != self.domain[j] {
          self.trail.push(Trail::Domain {
            i: j,
            domain: self.domain[j],
          });
          self.domain[j] = nd;
          queue.push(j);
        }
      }
      let can_j = (0..SHAPES.len()).any(|si| {
        self.domain[j] & shape_bit(SHAPES[si]) != 0
          && mask(SHAPES[si]) & (1 << (dir ^ 1)) != 0
      });
      if !can_j {
        let nd = self.domain[i] & !shapes_with(dir);
        if nd == 0 {
          return false;
        }
        if nd != self.domain[i] {
          self.trail.push(Trail::Domain {
            i,
            domain: self.domain[i],
          });
          self.domain[i] = nd;
          queue.push(i);
        }
      }
    }
    true
  }

  fn sealed(&mut self, i: usize) -> bool {
    let rt = self.root(i);
    self.ends[rt] == 0 && self.size[rt] < self.total_tiles
  }

  fn cascade(&mut self, queue: &mut Vec<usize>) -> bool {
    while let Some(i) = queue.pop() {
      if self.tiles[i] != '.' {
        continue;
      }
      let d = self.domain[i];
      if d == 0 {
        return false;
      }
      if d.is_power_of_two() {
        let mut q = Vec::new();
        if !self.assign(i, d.trailing_zeros() as usize, &mut q) {
          return false;
        }
        if self.sealed(i) {
          return false;
        }
        queue.extend(q);
      } else if !self.filter(i, queue) {
        return false;
      }
    }
    true
  }

  fn undo(&mut self, mark: usize) {
    while self.trail.len() > mark {
      match self.trail.pop().unwrap() {
        Trail::Assign { i, domain } => {
          self.tiles[i] = '.';
          self.domain[i] = domain;
        }
        Trail::Domain { i, domain } => {
          self.domain[i] = domain;
        }
        Trail::End { root, delta } => {
          self.ends[root] -= delta;
        }
        Trail::Union {
          child,
          parent,
          size,
          ends,
        } => {
          self.parent[child] = child;
          self.size[parent] = size;
          self.ends[parent] = ends;
        }
      }
    }
  }

  fn check_loop(&self) -> Option<usize> {
    let start = self.tiles.iter().position(|&shape| shape != '#')?;
    let mut seen = vec![false; self.tiles.len()];
    let mut stack = vec![start];
    let mut count = 0;
    while let Some(i) = stack.pop() {
      if seen[i] {
        continue;
      }
      seen[i] = true;
      count += 1;
      let m = mask(self.tiles[i]);
      for dir in 0..4 {
        let Some(j) = self.at(i, dir) else {
          continue;
        };
        if m & (1 << dir) != 0 && self.tiles[j] != '#' {
          stack.push(j);
        }
      }
    }
    if count != self.total_tiles {
      return None;
    }
    Some(
      self
        .tiles
        .iter()
        .enumerate()
        .map(|(i, &shape)| {
          base_time(shape) * (1 + i / self.cols + 1000 * (i % self.cols))
        })
        .sum(),
    )
  }

  fn search(&mut self) -> bool {
    let unassigned: Vec<usize> = (0..self.tiles.len())
      .filter(|&i| self.tiles[i] == '.')
      .collect();
    if unassigned.is_empty() {
      self.found = self.check_loop();
      return self.found.is_some();
    }
    let best = unassigned
      .into_iter()
      .min_by_key(|&i| self.domain[i].count_ones())
      .unwrap();
    let d = self.domain[best];
    for (si, &shape) in SHAPES.iter().enumerate() {
      if d & shape_bit(shape) == 0 {
        continue;
      }
      let mark = self.trail.len();
      let mut queue = vec![best];
      if self.assign(best, si, &mut queue)
        && !self.sealed(best)
        && self.cascade(&mut queue)
        && self.search()
      {
        self.undo(mark);
        return true;
      }
      self.undo(mark);
    }
    false
  }
}

pub fn part2(input: &str) -> usize {
  let mut grid = parse_input(input);
  deduce(&mut grid);
  let cols = grid[0].len();
  let mut solver = Solver::new(&grid.concat(), cols);
  solver.link();
  let mut queue: Vec<usize> = (0..solver.tiles.len())
    .filter(|&i| solver.tiles[i] == '.')
    .collect();
  assert!(solver.cascade(&mut queue));
  assert!(solver.search());
  solver.found.unwrap()
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT_TEST: &str = include_str!("input_test");
  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), 290_521);
    assert_eq!(part1(INPUT), 8_116_659_078);
  }

  #[test]
  fn part2_works() {
    assert_eq!(part2(INPUT_TEST), 662_985);
    assert_eq!(
      part2(
        "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."
      ),
      2_663_193
    );
    assert_eq!(part2(INPUT), 8_818_499_963);
  }
}
