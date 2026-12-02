use std::collections::HashMap;
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input/day01.txt")?;
    let lines: Vec<i32> = input.lines().map(|l| l.parse().unwrap()).collect();
    let mut count = HashMap::new();
    for line in lines {
        count.entry(line).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut pairs: Vec<_> = count.iter().map(|(k, v)| (v, k)).collect();
    pairs.sort();
    let part2 = pairs[0].1 * pairs[1].1 * pairs[2].1;
    pairs.reverse();
    let part1 = pairs[0].1 * pairs[1].1 * pairs[2].1;
    println!("{} {}", part1, part2);
    Ok(())
}
