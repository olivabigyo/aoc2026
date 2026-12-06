use std::collections::HashSet;
use std::default::Default;

fn trim(connections: &mut Vec<Vec<usize>>) -> Option<usize> {
    let edge: Vec<_> = connections
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            if x.len() > 1 && x.len() < 4 {
                Some((i, x.clone()))
            } else {
                None
            }
        })
        .collect();
    if edge.len() == 8 {
        return connections.iter().position(|x| x.len() == 4);
    }
    for (id, x) in edge {
        for n in x {
            connections[n].retain(|&y| y != id);
        }
        connections[id].clear();
    }
    None
}

fn coord(connections: &Vec<Vec<usize>>, corner: usize, edge: usize) -> Vec<Option<(i32, i32)>> {
    let other_edge = *connections[corner].iter().find(|&&y| y != edge).unwrap();
    let mut coords = vec![None; connections.len()];
    coords[corner] = Some((0, 0));
    coords[edge] = Some((1, 0));
    coords[other_edge] = Some((0, 1));
    let mut last = HashSet::new();
    last.insert(edge);
    last.insert(other_edge);
    loop {
        let mut current = HashSet::new();
        for &old in &last {
            for &n in &connections[old] {
                if coords[n].is_none() {
                    current.insert(n);
                }
            }
        }
        if current.is_empty() {
            break;
        }
        for &cur in &current {
            let ns: Vec<_> = connections[cur].iter().filter_map(|&y| coords[y]).collect();
            coords[cur] = match ns.len() {
                1 => {
                    if ns[0].0 == 0 {
                        Some((0, ns[0].1 + 1))
                    } else {
                        Some((ns[0].0 + 1, 0))
                    }
                }
                2 => Some((ns[0].0.max(ns[1].0), ns[0].1.max(ns[1].1))),
                _ => unreachable!(),
            };
        }
        last = current;
    }
    coords
}

fn main() {
    let mut connections: Vec<Vec<usize>> = Vec::new();
    let input = std::fs::read_to_string("input/day06.txt").unwrap();
    for line in input.lines() {
        let i = line.find('-').unwrap();
        let left = line[..i].parse().unwrap();
        for right in line[i + 1..].split(',') {
            let right = right.parse().unwrap();
            if connections.len() <= left {
                connections.resize_with(left + 1, Default::default);
            }
            if connections.len() <= right {
                connections.resize_with(right + 1, Default::default);
            }
            connections[left].push(right);
            connections[right].push(left);
        }
    }
    for (c, e) in connections
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            if x.len() == 2 {
                Some((i, x.clone()))
            } else {
                None
            }
        })
        .flat_map(|(i, x)| [(i, x[0]), (i, x[1])].into_iter())
    {
        let coords = coord(&connections, c, e);
        let (x1, y1) = coords[1].unwrap();
        let (x2, y2) = coords[2].unwrap();
        let (x3, y3) = coords[3].unwrap();
        let (x2026, y2026) = coords[2026].unwrap();
        if x1 - x2 == 47 - 29 && x3 - x1 == 56 - 47 && y2 - y1 == 59 - 30 && y3 - y1 == 35 - 30 {
            println!("part2: {},{}", x2026 - x1 + 47, y2026 - y1 + 30);
        }
    }
    let part1 = loop {
        if let Some(c) = trim(&mut connections) {
            break c;
        }
    };
    println!("part1: {part1}");
}
