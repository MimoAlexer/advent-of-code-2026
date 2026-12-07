# Advent of Code 2026 - Rust

Solutions to both parts of Days 1–6 of [Advent of Code 2026](https://adventofcode.com/2026).
Day 7 currently includes Part 1 only. Uses stable Rust with no external crates.

```sh
cargo run --release -- 1 1 inputs/day01.txt
cat inputs/day01.txt | cargo run --release -- 1 2
```

Arguments are `DAY PART [INPUT_FILE]`. Without a file, the program reads standard input.
The public library entry point is `advent_of_code_2026::solve(day, part, input)`.
It returns the answer as a string, or an error for unsupported days or parts.

## Verification

```sh
cargo fmt -- --check
cargo test --locked
cargo build --release --locked
```

| Day | Technique |
|---|---|
| 1 | Count frequencies, then rank the IDs |
| 2 | Modular distance and a reverse sweep of the color cycle |
| 3 | Identify squares by rotating their diagonals |
| 4 | Find the smallest period with no conflicting known colors |
| 5 | Breadth-first search over distinct display values |
| 6 | Recover coordinates from graph distances and align to known lights |
| 7 (Part 1) | Evaluate the target location’s dependencies using exact midpoints |

Personal input files go under the ignored `inputs/` directory. Puzzle statements
and inputs are not redistributed. Tests use independently constructed cases.
Implementation generated with AI assistance. No answers are submitted to Advent of Code.
