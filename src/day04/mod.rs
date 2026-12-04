fn solution_exists(barcode: &[u8], len: usize) -> bool {
  for i in 0..len {
    let mut k = None;
    let mut j = i;
    while j < barcode.len() {
      let c = barcode[j];
      if c != b'?' {
        if let Some(k) = k {
          if k != c {
            return false;
          }
        } else {
          k = Some(c);
        }
      }
      j += len;
    }
  }

  true
}

fn solution_len(barcode: &[u8]) -> usize {
  (1..=barcode.len())
    .find(|&len| solution_exists(barcode, len))
    .unwrap()
}

pub fn part1(input: &str) -> usize {
  input
    .lines()
    .map(|line| solution_len(line.as_bytes()))
    .sum()
}

pub fn part2(input: &str) -> usize {
  solution_len(
    &input
      .bytes()
      .filter(|c| !c.is_ascii_whitespace())
      .collect::<Vec<_>>(),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  const INPUT: &str = include_str!("input");

  #[test]
  fn part1_works() {
    assert_eq!(part1("o??v???y"), 5);
    assert_eq!(part1("??bg?v??"), 4);
    assert_eq!(part1("??b?????"), 1);
    assert_eq!(part1(INPUT), 7928);
  }

  #[test]
  fn part2_works() {
    assert_eq!(
      part2(
        "rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r"
      ),
      16
    );

    assert_eq!(part2(INPUT), 1844);
  }
}
