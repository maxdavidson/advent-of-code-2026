type Range = [i64; 2];

#[derive(Clone, Copy)]
enum Op {
  Add(i64),
  Sub(i64),
}

#[derive(Clone, Copy)]
enum Guard {
  Lt(i64),
  Gt(i64),
}

#[derive(Clone, Copy)]
struct Instr {
  op: Op,
  guard: Option<Guard>,
}

fn parse(line: &str) -> Instr {
  let (instruction, condition) = line.split_once(" if ").unwrap_or((line, ""));
  let (_, rhs) = instruction.split_once(" = ").unwrap();
  let mut tokens = rhs.split(' ');
  let a = tokens.next().unwrap();
  let sign = tokens.next().unwrap();
  let b = tokens.next().unwrap();
  let op = if a == "acc" {
    assert_eq!(sign, "+");
    Op::Add(b.parse().unwrap())
  } else {
    assert_eq!(sign, "-");
    Op::Sub(a.parse().unwrap())
  };
  let guard = if condition.is_empty() {
    None
  } else {
    let (lhs, cmp) = condition.split_once(' ').unwrap();
    assert_eq!(lhs, "acc");
    let (rel, num) = cmp.split_once(' ').unwrap();
    let right = num.parse().unwrap();
    Some(match rel {
      "<" => Guard::Lt(right),
      ">" => Guard::Gt(right),
      _ => unreachable!(),
    })
  };
  Instr { op, guard }
}

const fn apply(acc: i64, instr: Instr) -> i64 {
  let runs = match instr.guard {
    Some(Guard::Lt(y)) => acc < y,
    Some(Guard::Gt(y)) => acc > y,
    None => true,
  };
  if !runs {
    return acc;
  }
  match instr.op {
    Op::Add(c) => acc + c,
    Op::Sub(c) => c - acc,
  }
}

pub fn part1(input: &str) -> i64 {
  input.lines().map(parse).fold(2026, apply)
}

fn preimage(pre: &[Range], instr: &Instr) -> Vec<Range> {
  let runs: Vec<Range> = match instr.op {
    Op::Add(c) => pre.iter().map(|&[lo, hi]| [lo - c, hi - c]).collect(),
    Op::Sub(c) => pre.iter().rev().map(|&[lo, hi]| [c - hi, c - lo]).collect(),
  };
  match instr.guard {
    Some(Guard::Lt(y)) => {
      let mut out = clip(&runs, [i64::MIN, y - 1]);
      out.extend(clip(pre, [y, i64::MAX]));
      out
    }
    Some(Guard::Gt(y)) => {
      let mut out = clip(pre, [i64::MIN, y]);
      out.extend(clip(&runs, [y + 1, i64::MAX]));
      out
    }
    None => runs,
  }
}

fn clip(ranges: &[Range], bounds: Range) -> Vec<Range> {
  ranges
    .iter()
    .map(|&[lo, hi]| [lo.max(bounds[0]), hi.min(bounds[1])])
    .filter(|&[lo, hi]| lo <= hi)
    .collect()
}

fn merge(ranges: Vec<Range>) -> Vec<Range> {
  let mut merged: Vec<Range> = Vec::with_capacity(ranges.len());
  for [lo, hi] in ranges {
    match merged.last_mut() {
      Some(prev) if lo <= prev[1] + 1 => prev[1] = hi,
      _ => merged.push([lo, hi]),
    }
  }
  merged
}

pub fn part2(input: &str) -> i64 {
  input
    .lines()
    .rev()
    .map(parse)
    .fold(vec![[2026, 2026]], |pre, instr| {
      merge(preimage(&pre, &instr))
    })
    .iter()
    .map(|&[lo, hi]| hi - lo + 1)
    .sum()
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT_TEST: &str = include_str!("input_test");
  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1(INPUT_TEST), 3545);
    assert_eq!(part1(INPUT), 5_083_369);
  }

  #[test]
  fn part2_works() {
    assert_eq!(part2(INPUT_TEST), 40);
    assert_eq!(part2(INPUT), 175_503_000_579_814);
  }
}
