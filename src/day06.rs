use crate::Answer;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Graph = BTreeMap<u64, BTreeSet<u64>>;

pub fn solve(input: &str, part: u8) -> Answer {
    if part != 1 {
        return Err("Day 6 Part 2 is not implemented".into());
    }

    let wires = parse(input)?;
    let side = wires.len().isqrt();
    if side * side != wires.len() || side % 2 == 0 {
        return Err("expected a nonempty, odd square grid of lights".into());
    }
    if side == 1 {
        return Ok(wires.first_key_value().unwrap().0.to_string());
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
