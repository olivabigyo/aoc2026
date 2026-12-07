use std::collections::HashMap;

#[derive(Debug, Clone)]
enum Instruction {
    At(i32, i32),
    From(i32, i32, String),
    Between(String, String),
}

use Instruction::*;

fn find(locations: &mut HashMap<String, Instruction>, location: String) -> (i32, i32) {
    match locations[&location].clone() {
        At(x, y) => (x, y),
        From(x, y, l) => {
            let (lx, ly) = find(locations, l);
            locations.insert(location, At(lx + x, ly + y));
            (lx + x, ly + y)
        }
        Between(a, b) => {
            let (ax, ay) = find(locations, a);
            let (bx, by) = find(locations, b);
            locations.insert(location, At((ax + bx) / 2, (ay + by) / 2));
            ((ax + bx) / 2, (ay + by) / 2)
        }
    }
}

fn main() {
    let input = std::fs::read_to_string("input/day07.txt").unwrap();
    let mut locations = HashMap::new();
    for line in input.lines() {
        let parse_pair = |s: &str| {
            let xy: Vec<_> = s.split(',').map(|q| q.parse().unwrap()).collect();
            (xy[0], xy[1])
        };
        let words: Vec<_> = line.split(' ').collect();
        let location = words[0].to_string();
        if words[2] == "at" {
            let (x, y) = parse_pair(words[3]);
            locations.insert(location, At(x, y));
            continue;
        }
        if words[2] == "between" {
            locations.insert(
                location,
                Between(words[3].to_string(), words[5].to_string()),
            );
            continue;
        }
        let (x, y) = parse_pair(words[2]);
        locations.insert(location, From(x, y, words[4].to_string()));
    }
    let (part1x, part1y) = find(&mut locations, "SHOVEL".to_string());

    println!("part1: {part1x},{part1y}");
}
