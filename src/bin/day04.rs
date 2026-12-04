fn fits(s: &str, l: usize) -> bool {
    let mut v = vec!['?'; l];
    for (i, c) in s.chars().enumerate() {
        if c == '?' {
            continue;
        }
        let x = &mut v[i % l];
        if c != *x && *x != '?' {
            return false;
        }
        *x = c;
    }
    true
}

fn main() {
    let input = std::fs::read_to_string("input/day04.txt").unwrap();
    let lines: Vec<_> = input.lines().collect();
    let mut part1 = 0;
    for line in &lines {
        part1 += (1..).find(|&l| fits(line, l)).unwrap();
    }
    println!("{}", part1);
    let bigline: String = lines.iter().flat_map(|s| s.chars()).collect();
    let part2 = (1..).find(|&l| fits(&bigline, l)).unwrap();
    println!("{}", part2);
}
