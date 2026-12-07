use std::collections::{BTreeMap, HashSet};

type Coord = [i64; 2];

enum Instruction<'a> {
  At(Coord),
  From(Coord, &'a str),
  Between(&'a str, &'a str),
}

fn parse_input(input: &str) -> BTreeMap<&str, Vec<Instruction<'_>>> {
  let mut instructions: BTreeMap<&str, Vec<Instruction<'_>>> = BTreeMap::new();

  for line in input.lines() {
    let (name, rest) = line.split_once(" is ").unwrap();

    let instruction = if let Some(coords) = rest.strip_prefix("at ") {
      let (x, y) = coords.split_once(',').unwrap();
      Instruction::At([x.parse().unwrap(), y.parse().unwrap()])
    } else if let Some((delta, src)) = rest.split_once(" from ") {
      let (dx, dy) = delta.split_once(',').unwrap();
      Instruction::From([dx.parse().unwrap(), dy.parse().unwrap()], src)
    } else {
      let (a, b) = rest
        .strip_prefix("between ")
        .unwrap()
        .split_once(" and ")
        .unwrap();
      Instruction::Between(a, b)
    };

    instructions.entry(name).or_default().push(instruction);
  }

  instructions
}

fn resolve<'a>(
  instructions: &BTreeMap<&'a str, Vec<Instruction<'a>>>,
  name: &'a str,
  seen: &mut HashSet<&'a str>,
) -> Option<Coord> {
  if !seen.insert(name) {
    return None;
  }

  let result = instructions.get(name).and_then(|list| {
    list.iter().find_map(|instruction| match instruction {
      Instruction::At(coord) => Some(*coord),
      Instruction::From([dx, dy], src) => {
        resolve(instructions, src, seen).map(|[x, y]| [x + dx, y + dy])
      }
      Instruction::Between(a, b) => {
        let [ax, ay] = resolve(instructions, a, seen)?;
        let [bx, by] = resolve(instructions, b, seen)?;
        Some([ax.midpoint(bx), ay.midpoint(by)])
      }
    })
  });

  seen.remove(name);
  result
}

pub fn part1(input: &str) -> Coord {
  let instructions = parse_input(input);
  resolve(&instructions, "SHOVEL", &mut HashSet::new()).unwrap()
}

type Row = (BTreeMap<usize, f64>, [f64; 2]);

fn eliminate(target: &mut Row, factor: f64, source: &Row) {
  let (row, rhs) = target;
  let (src, [sx, sy]) = source;
  for (&key, &value) in src {
    *row.entry(key).or_default() -= factor * value;
  }
  row.retain(|_, v| *v != 0.0);
  rhs[0] -= factor * sx;
  rhs[1] -= factor * sy;
}

pub fn part2(input: &str) -> Coord {
  let mut ids = BTreeMap::new();
  let mut id = |name| {
    let next = ids.len();
    *ids.entry(name).or_insert(next)
  };

  let mut pivots = BTreeMap::new();

  for (name, list) in parse_input(input) {
    let n = id(name);
    for instruction in list {
      let mut terms = BTreeMap::new();
      let [cx, cy] = match instruction {
        Instruction::At([x, y]) => {
          *terms.entry(n).or_default() += 1.0;
          [x, y]
        }
        Instruction::From([dx, dy], src) => {
          *terms.entry(n).or_default() += 1.0;
          *terms.entry(id(src)).or_default() -= 1.0;
          [dx, dy]
        }
        Instruction::Between(a, b) => {
          *terms.entry(n).or_default() += 2.0;
          *terms.entry(id(a)).or_default() -= 1.0;
          *terms.entry(id(b)).or_default() -= 1.0;
          [0, 0]
        }
      };

      terms.retain(|_, v| *v != 0.0);

      #[expect(
        clippy::cast_precision_loss,
        reason = "values stay far below 2^53"
      )]
      let mut row = (terms, [cx as f64, cy as f64]);

      while let Some(&key) = row.0.keys().find(|key| pivots.contains_key(*key))
      {
        let factor = row.0[&key];
        eliminate(&mut row, factor, &pivots[&key]);
      }

      let Some(&p) = row.0.keys().next() else {
        continue;
      };
      let f = row.0[&p];
      for v in row.0.values_mut() {
        *v /= f;
      }
      row.1[0] /= f;
      row.1[1] /= f;

      for stored in pivots.values_mut() {
        if let Some(g) = stored.0.get(&p).copied() {
          eliminate(stored, g, &row);
        }
      }

      pivots.insert(p, row);
    }
  }

  let (row, [x, y]) = &pivots[&ids["X"]];
  assert_eq!(row.len(), 1);
  assert!(x.fract() == 0.0 && y.fract() == 0.0);

  #[expect(clippy::cast_possible_truncation, reason = "checked to be integers")]
  let coords = [x.round() as i64, y.round() as i64];
  coords
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT_TEST: &str = include_str!("input_test");
  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), [10_185, 13_797]);
    assert_eq!(part1(INPUT), [16_372, 16_681]);
  }

  #[test]
  fn part2_works() {
    assert_eq!(
      part2("A is at 1,2\nX is +0,+0 from X\nX is +1,+1 from A"),
      [2, 3]
    );
    assert_eq!(part2(INPUT), [17_808, 14_704]);
  }
}
