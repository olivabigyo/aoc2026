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
    let part2 = input
        .lines()
        .rfold(vec![2026], |mut set, line| {
            let mut words = line.split(' ');
            dbg!(set.len());
            let left = words.nth(2).unwrap();
            let right = words.nth(1).unwrap();
            let num1: i64 = if left == "acc" { right } else { left }.parse().unwrap();
            let cond = words.nth(2);
            let num2 = words.nth(0).map(|n| n.parse().unwrap()).unwrap_or_default();
            let check = |n| {
                cond.is_none()
                    || if cond == Some("<") {
                        n < num2
                    } else {
                        n > num2
                    }
            };
            let prevs: Vec<_> = set
                .iter()
                .filter_map(|&acc| {
                    let prev = if left == "acc" {
                        acc - num1
                    } else {
                        num1 - acc
                    };
                    if check(prev) { Some(prev) } else { None }
                })
                .collect();
            set.retain(|&acc| !check(acc));
            set.extend(prevs);
            set.sort();
            set.dedup();
            set
        })
        .len();
    println!("part1: {part1}");
    println!("part2: {part2}");
}
