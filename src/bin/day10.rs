use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
struct State {
    steps: u64,
    pos: Vec<(usize, usize)>,
    heur: u64,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.steps + other.heur)
            .cmp(&(self.steps + self.heur))
            .then_with(|| self.pos.cmp(&other.pos))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let input = std::fs::read_to_string("input/day10.txt").unwrap();
    let mut lines = input.lines();
    let mut part1 = 1;
    let mut part2 = 1;
    loop {
        let kulupu: Vec<Vec<char>> = lines
            .by_ref()
            .take_while(|l| !l.is_empty())
            .map(|l| l.chars().collect())
            .collect();
        if kulupu.is_empty() {
            break;
        }
        let mut dists = vec![vec![u64::MAX; kulupu[0].len()]; kulupu.len()];
        let mut queue = VecDeque::new();
        for y in 0..kulupu.len() {
            for x in 0..kulupu[0].len() {
                if kulupu[y][x] == 'S' {
                    queue.push_back((x, y));
                    dists[y][x] = 0;
                }
            }
        }
        while let Some((x, y)) = queue.pop_front() {
            let dist = dists[y][x] + 1;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let y = (y as isize + dy) as usize;
                let x = (x as isize + dx) as usize;
                if kulupu[y][x] == '#' {
                    continue;
                }
                if dists[y][x] > dist {
                    dists[y][x] = dist;
                    queue.push_back((x, y));
                }
            }
        }
        part1 *= kulupu
            .iter()
            .zip(dists.iter())
            .flat_map(|(k, d)| k.iter().zip(d.iter()))
            .filter_map(|(k, d)| if *k != '@' { None } else { Some(d) })
            .sum::<u64>();

        let robots: Vec<(usize, usize)> = kulupu
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter_map(move |(x, c)| if *c == '@' { Some((x, y)) } else { None })
            })
            .collect();
        let remains = |pos: &[(usize, usize)]| pos.iter().map(|&(x, y)| dists[y][x]).max().unwrap();
        let mut heap = BinaryHeap::new();
        let mut visited = HashSet::new();
        let heur0 = remains(&robots);
        heap.push(State {
            steps: 0,
            pos: robots,
            heur: heur0,
        });
        let steps = loop {
            let State { steps, pos, heur } = heap.pop().unwrap();
            if visited.contains(&pos) {
                continue;
            }
            visited.insert(pos.clone());
            if heur == 0 {
                break steps;
            }
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let pos: Vec<_> = pos
                    .iter()
                    .map(|&(x, y)| {
                        let x1 = (x as isize + dx) as usize;
                        let y1 = (y as isize + dy) as usize;
                        if kulupu[y1][x1] != '#' {
                            (x1, y1)
                        } else {
                            (x, y)
                        }
                    })
                    .collect();
                let heur = remains(&pos);
                heap.push(State {
                    steps: steps + 1,
                    pos,
                    heur,
                });
            }
        };
        part2 *= steps;
    }
    println!("part1: {part1}");
    println!("part2: {part2}");
}
