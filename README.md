# advent-of-code-2026

[![CI](https://github.com/maxdavidson/advent-of-code-2026/actions/workflows/ci.yaml/badge.svg?branch=main)](https://github.com/maxdavidson/advent-of-code-2026/actions/workflows/ci.yaml?query=branch%3Amain)

Solutions to [Advent of Code 2026](https://adventofcode.com/2026).

## Setup

Install [rustup](https://rustup.rs), then:

```sh
brew install cargo-deny cargo-nextest git-crypt
```

## Usage

Start a new day by copying the template, then add it to `src/lib.rs`:

```sh
cp -R src/day00 src/day01
```

Run the tests for one day, or for every day:

```sh
cargo nextest run --release day01
cargo nextest run --release
```

Run the other checks that CI runs:

```sh
cargo clippy --all-targets
cargo fmt --check
cargo deny check advisories sources
```

## Puzzle inputs

Puzzle inputs are [not to be redistributed](https://adventofcode.com/2026/about), so everything in a `src/day*` folder except Rust code is encrypted with [git-crypt](https://github.com/AGWA/git-crypt). The tests need the key, which is stored in the repo encrypted to my GPG key. In a new clone, run this before committing anything:

```sh
git-crypt unlock
```

Two things to watch out for:

- Anything a failing test prints ends up in the public CI logs, so don't print puzzle input in code you push.
- Don't commit empty files in a day's folder. Git shows them as modified once encrypted.
