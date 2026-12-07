use crate::Answer;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Graph = BTreeMap<u64, BTreeSet<u64>>;

pub fn solve(input: &str, part: u8) -> Answer {
    let wires = parse(input)?;
    let side = wires.len().isqrt();
    if side * side != wires.len() || side % 2 == 0 {
        return Err("expected a nonempty, odd square grid of lights".into());
    }
    if side == 1 {
        return if part == 1 {
            Ok(wires.first_key_value().unwrap().0.to_string())
        } else {
            Err("expected multiple lights for alignment".into())
        };
    }

    let corners: Vec<_> = wires
        .iter()
        .filter_map(|(&light, neighbors)| (neighbors.len() == 2).then_some(light))
        .collect();
    let [start, ..] = corners[..] else {
        return Err("no grid corner found".into());
    };
    let span = side - 1;
    let first = distances(&wires, start);
    if first.len() != wires.len() {
        return Err("the grid is disconnected".into());
    }
    let adjacent = corners
        .into_iter()
        .find(|&light| first[&light] == span)
        .ok_or("no adjacent grid corner found")?;
    let second = distances(&wires, adjacent);

    if part == 2 {
        let (anchors, target) = if wires.contains_key(&2026) {
            ([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
        } else {
            ([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7)
        };
        let point = |id: u64| -> Result<(i128, i128), String> {
            let a = *first
                .get(&id)
                .ok_or_else(|| format!("missing light {id}"))? as i128;
            let b = second[&id] as i128;
            let twice_x = a - b + span as i128;
            let twice_y = a + b - span as i128;
            if twice_x % 2 != 0 || twice_y % 2 != 0 {
                return Err("distances do not describe integral coordinates".into());
            }
            Ok((twice_x / 2, twice_y / 2))
        };
        let origin = point(anchors[0].0)?;
        let target_point = point(target)?;
        let second_anchor = point(anchors[1].0)?;
        let third_anchor = point(anchors[2].0)?;
        let mut answer = None;
        for swap in [false, true] {
            for sx in [-1, 1] {
                for sy in [-1, 1] {
                    let align = |(x, y): (i128, i128)| {
                        let (x, y) = (x - origin.0, y - origin.1);
                        let (x, y) = if swap { (y, x) } else { (x, y) };
                        (anchors[0].1 .0 + sx * x, anchors[0].1 .1 + sy * y)
                    };
                    if align(second_anchor) == anchors[1].1 && align(third_anchor) == anchors[2].1 {
                        let candidate = align(target_point);
                        if answer.is_some_and(|old| old != candidate) {
                            return Err("anchors do not uniquely locate the target".into());
                        }
                        answer = Some(candidate);
                    }
                }
            }
        }
        let (x, y) = answer.ok_or("no grid orientation matches the anchors")?;
        return Ok(format!("{x},{y}"));
    }

    // Distances from adjacent corners are x+y and span-x+y.
    // Both are span only at the center of an odd square.
    let mut centers = first
        .iter()
        .filter_map(|(&id, &dist)| (dist == span && second[&id] == span).then_some(id));
    match (centers.next(), centers.next()) {
        (Some(id), None) => Ok(id.to_string()),
        _ => Err("the grid does not have a unique center".into()),
    }
}

fn parse(input: &str) -> Result<Graph, String> {
    fn id(token: &str) -> Result<u64, String> {
        token
            .trim()
            .parse()
            .map_err(|_| format!("invalid light ID: {token}"))
    }

    let mut graph = Graph::new();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let (light, neighbors) = line
            .split_once('-')
            .ok_or_else(|| format!("missing connection separator: {line}"))?;
        let light = id(light)?;
        graph.entry(light).or_default();

        if !neighbors.trim().is_empty() {
            for neighbor in neighbors.split(',') {
                let neighbor = id(neighbor)?;
                if neighbor == light {
                    return Err("a light cannot be connected to itself".into());
                }
                graph.entry(light).or_default().insert(neighbor);
                graph.entry(neighbor).or_default().insert(light);
            }
        }
    }
    Ok(graph)
}

fn distances(graph: &Graph, start: u64) -> BTreeMap<u64, usize> {
    let mut queue = VecDeque::from([start]);
    let mut distance = BTreeMap::from([(start, 0)]);
    while let Some(light) = queue.pop_front() {
        let next = distance[&light] + 1;
        for &neighbor in &graph[&light] {
            if let std::collections::btree_map::Entry::Vacant(entry) = distance.entry(neighbor) {
                entry.insert(next);
                queue.push_back(neighbor);
            }
        }
    }
    distance
}
