use std::collections::{HashMap, HashSet};
mod day05;
mod day06;
mod day07;

pub type Answer = Result<String, String>;

pub fn solve(day: u8, part: u8, input: &str) -> Answer {
    if !(1..=2).contains(&part) {
        return Err("part must be 1..2".into());
    }
    let input = input.replace("\r\n", "\n");
    match day {
        1 => d01(&input, part),
        2 => d02(&input, part),
        3 => Ok(d03(&input, part).to_string()),
        4 => Ok(d04(&input, part).to_string()),
        5 => day05::solve(&input, part),
        6 => day06::solve(&input, part),
        7 => day07::solve(&input, part),
        _ => Err(format!("day {day} is not implemented")),
    }
}

fn d01(s: &str, part: u8) -> Answer {
    use std::cmp::Reverse;
    let mut counts = HashMap::new();
    for token in s.split_whitespace() {
        let id: u128 = token.parse().map_err(|_| format!("invalid ID: {token}"))?;
        *counts.entry(id).or_insert(0usize) += 1;
    }
    let mut ids: Vec<_> = counts.into_iter().collect();
    if ids.len() < 3 {
        return Err("need at least three distinct IDs".into());
    }
    if part == 1 {
        ids.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
    } else {
        ids.sort_unstable_by_key(|&(id, count)| (count, id));
    }
    ids.iter()
        .take(3)
        .try_fold(1u128, |p, &(id, _)| {
            p.checked_mul(id)
                .ok_or_else(|| "ID product overflow".to_string())
        })
        .map(|answer| answer.to_string())
}

fn d02(s: &str, part: u8) -> Answer {
    let mut counts = [0usize; 6];
    let mut position = 0;
    let mut distance = 0;
    for c in s.trim().bytes() {
        let next = b"roygbv"
            .iter()
            .position(|&color| color == c)
            .ok_or_else(|| format!("invalid color: {}", char::from(c)))?;
        let advance = (next + 6 - position) % 6;
        distance += if advance == 0 { 6 } else { advance };
        position = next;
        counts[next] += 1;
    }
    if part == 2 {
        // Each step would move six slots if its backward cost were zero.
        // Sweep backward from red, visiting each used color in order, to
        // pay exactly the backward distance to the farthest required color.
        let loss = (1..6)
            .rev()
            .find(|&offset| counts[6 - offset] > 0)
            .unwrap_or(0);
        distance = 6 * counts.iter().sum::<usize>() - loss;
    }
    Ok(distance.to_string())
}

fn d03(s: &str, part: u8) -> usize {
    let points: Vec<_> = s
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.bytes()
                .enumerate()
                .filter(|&(_, c)| c == b'#')
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect();
    let trees: HashSet<_> = points.iter().copied().collect();
    let mut diagonals = 0;
    for (i, &(x, y)) in points.iter().enumerate() {
        for &(u, v) in &points[i + 1..] {
            let (dx, dy) = (u - x, v - y);
            if (dx + dy) % 2 != 0 || (part == 1 && dx.abs() != dy.abs()) {
                continue;
            }
            // Rotate the half-diagonal around its midpoint by 90 degrees.
            let (mx, my) = (x + u, y + v);
            let a = ((mx - dy) / 2, (my + dx) / 2);
            let b = ((mx + dy) / 2, (my - dx) / 2);
            diagonals += usize::from(trees.contains(&a) && trees.contains(&b));
        }
    }
    diagonals / 2
}

fn d04(s: &str, part: u8) -> usize {
    if part == 1 {
        s.split_whitespace()
            .map(|line| shortest_period(line.as_bytes()))
            .sum()
    } else {
        let combined: Vec<_> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
        shortest_period(&combined)
    }
}

fn shortest_period(s: &[u8]) -> usize {
    let known: Vec<_> = s
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, c)| c != b'?')
        .collect();
    let mut slots = vec![0; s.len()];
    for width in 1..s.len() {
        slots[..width].fill(0);
        if known.iter().all(|&(i, color)| {
            let slot = &mut slots[i % width];
            if *slot != 0 && *slot != color {
                return false;
            }
            *slot = color;
            true
        }) {
            return width;
        }
    }
    s.len()
}
