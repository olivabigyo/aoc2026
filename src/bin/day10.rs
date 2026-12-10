use std::collections::VecDeque;

fn main() {
    let input = std::fs::read_to_string("input/day10.txt").unwrap();
    let mut lines = input.lines();
    let mut part1 = 1;
    loop {
        let kulupu: Vec<Vec<char>> = lines
            .by_ref()
            .take_while(|l| *l != "")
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
    }
    println!("part1: {part1}");
}
