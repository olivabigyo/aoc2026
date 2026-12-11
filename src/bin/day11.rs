fn main() {
    let input = std::fs::read_to_string("input/day11.txt").unwrap();
    let part1 = input.lines().fold(2026, |acc, line| {
        let mut words = line.split(' ');
        let left = words.nth(2).unwrap();
        let right = words.nth(1).unwrap();
        let result = if left == "acc" {
            acc + right.parse::<i64>().unwrap()
        } else {
            left.parse::<i64>().unwrap() - acc
        };
        if let Some(cond) = words.nth(2) {
            let num = words.nth(0).unwrap().parse().unwrap();
            if if cond == "<" { acc < num } else { acc > num } {
                result
            } else {
                acc
            }
        } else {
            result
        }
    });
    println!("part1: {part1}");
}
