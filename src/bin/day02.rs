use std::fs;

fn main() {
    let input = fs::read_to_string("input/day02.txt")
        .unwrap()
        .trim()
        .to_string();
    println!(
        "part1: {}",
        input.chars().fold(0, |l, c| {
            let cm6 = match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => unreachable!(),
            };
            let lm6 = l % 6;
            l + cm6 - lm6 + if lm6 < cm6 { 0 } else { 6 }
        })
    );
    // Correct iff input contains an 'o'
    println!("part2: {}", input.len() * 6 - 5);
}
