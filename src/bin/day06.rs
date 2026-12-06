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
    let part1 = loop {
        if let Some(c) = trim(&mut connections) {
            break c;
        }
    };
    println!("part1: {part1}");
}
