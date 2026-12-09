fn parse_input(input: &str) -> (Vec<u8>, usize) {
  let cols = input.lines().next().unwrap().len();
  (input.lines().flat_map(str::bytes).collect(), cols)
}

const fn mask(shape: u8) -> u8 {
  match shape {
    b'|' => 0b0011,
    b'-' => 0b1100,
    b'F' => 0b1010,
    b'7' => 0b0110,
    b'L' => 0b1001,
    b'J' => 0b0101,
    _ => 0,
  }
}

const fn base_time(shape: u8) -> usize {
  match shape {
    b'|' => 2,
    b'-' => 3,
    b'F' => 5,
    b'7' => 7,
    b'L' => 11,
    b'J' => 13,
    _ => 0,
  }
}

const SHAPES: [u8; 6] = *b"|-F7LJ";

const fn shapes_with(dir: usize) -> u8 {
  let mut m = 0;
  let mut i = 0;
  while i < SHAPES.len() {
    if mask(SHAPES[i]) & (1 << dir) != 0 {
      m |= 1 << i;
    }
    i += 1;
  }
  m
}

fn candidates(tiles: &[u8], cols: usize, i: usize) -> u8 {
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
    if neighbor == b'#' {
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
  for (si, &shape) in SHAPES.iter().enumerate() {
    let m = mask(shape);
    if (m | permit) == permit && m & required == required {
      domain |= 1 << si;
    }
  }
  domain
}

fn deduce(tiles: &mut [u8], cols: usize) {
  loop {
    let mut changed = false;
    for i in 0..tiles.len() {
      if tiles[i] == b'.' {
        let domain = candidates(tiles, cols, i);
        if domain.is_power_of_two() {
          tiles[i] = SHAPES[domain.trailing_zeros() as usize];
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
  let (tiles, cols) = parse_input(input);
  let mut tiles = tiles;
  deduce(&mut tiles, cols);
  tiles
    .iter()
    .enumerate()
    .map(|(i, &shape)| base_time(shape) * (1 + i / cols + 1000 * (i % cols)))
    .sum()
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
  tiles: Vec<u8>,
  domain: Vec<u8>,
  total_tiles: usize,
  parent: Vec<usize>,
  size: Vec<usize>,
  ends: Vec<i32>,
  trail: Vec<Trail>,
  dots: Vec<usize>,
}

impl Solver {
  fn new(tiles: &[u8], cols: usize) -> Self {
    let mut domain = vec![0; tiles.len()];
    let mut total_tiles = 0;
    for (i, &shape) in tiles.iter().enumerate() {
      if shape != b'#' {
        total_tiles += 1;
      }
      if shape == b'.' {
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
      dots: Vec::new(),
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
        if m & (1 << dir) == 0 {
          continue;
        }
        if self.tiles[j] == b'.' {
          let rt = self.root(i);
          self.ends[rt] += 1;
        } else if mask(self.tiles[j]) & (1 << (dir ^ 1)) != 0 {
          self.union(i, j);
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
      let points = m & (1 << dir) != 0;
      let Some(j) = self.at(i, dir) else {
        if points {
          return false;
        }
        continue;
      };
      match self.tiles[j] {
        b'#' => {
          if points {
            return false;
          }
        }
        b'.' => {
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
      if self.tiles[j] != b'.' {
        continue;
      }
      if self.domain[i] & shapes_with(dir) == 0 {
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
      if self.domain[j] & shapes_with(dir ^ 1) == 0 {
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

  fn sealed(&self, i: usize) -> bool {
    let rt = self.root(i);
    self.ends[rt] == 0 && self.size[rt] < self.total_tiles
  }

  fn cascade(&mut self, queue: &mut Vec<usize>) -> bool {
    while let Some(i) = queue.pop() {
      if self.tiles[i] != b'.' {
        continue;
      }
      let d = self.domain[i];
      if d == 0 {
        return false;
      }
      if d.is_power_of_two() {
        if !self.assign(i, d.trailing_zeros() as usize, queue) {
          return false;
        }
        if self.sealed(i) {
          return false;
        }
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
          self.tiles[i] = b'.';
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
    let start = self.tiles.iter().position(|&shape| shape != b'#')?;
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
        if m & (1 << dir) != 0 && self.tiles[j] != b'#' {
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

  fn search(&mut self) -> Option<usize> {
    let Some(best) = self
      .dots
      .iter()
      .copied()
      .filter(|&i| self.tiles[i] == b'.')
      .min_by_key(|&i| self.domain[i].count_ones())
    else {
      return self.check_loop();
    };
    let d = self.domain[best];
    for (si, _) in SHAPES.iter().enumerate() {
      if d & (1 << si) == 0 {
        continue;
      }
      let mark = self.trail.len();
      let mut queue = Vec::new();
      if self.assign(best, si, &mut queue)
        && !self.sealed(best)
        && self.cascade(&mut queue)
        && let Some(found) = self.search()
      {
        self.undo(mark);
        return Some(found);
      }
      self.undo(mark);
    }
    None
  }
}

pub fn part2(input: &str) -> usize {
  let (mut tiles, cols) = parse_input(input);
  deduce(&mut tiles, cols);
  let mut solver = Solver::new(&tiles, cols);
  solver.link();
  solver.dots = (0..tiles.len()).filter(|&i| tiles[i] == b'.').collect();
  let mut queue: Vec<usize> = solver.dots.clone();
  assert!(solver.cascade(&mut queue));
  solver.search().unwrap()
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
