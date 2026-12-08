

// returns the smallest i st. i * (i + 1) / 2 >= n
fn inverse_binomial(n: i64) -> i64 {
    let mut a = (2*n).isqrt() + 2;  // 2, just to be safe
    while n <= a * (a + 1) / 2 {
        a -= 1;
    }
    a + 1
}

// p is 0-based
fn char_at_pos(s: &str, p: i64) -> char {
    let l = s.len() as i64;
    if p < l {
        return s.chars().nth(p as usize).unwrap();
    }
    let iteration = inverse_binomial(p + 1 - l);
    let offset = p - l - iteration * (iteration - 1) / 2; // 0 <= _ < iteration
    let comes_from = iteration - 1 + iteration - offset - 1;
    char_at_pos(s, comes_from)
}

fn main() {
    let input = std::fs::read_to_string("input/day08.txt").unwrap();
    let words: Vec<_> = input.split_whitespace().collect();
    let initial_word = words[1].to_string();
    let start: usize = words[4].parse().unwrap();
    let length: usize = words[7].parse().unwrap();

    let mut word = initial_word.clone();
    let mut i = 1;
    while word.len() < start + length {
        word.extend(word[i - 1..i - 1 + i].to_string().chars().rev());
        i += 1;
    }
    println!("part1: {}", &word[start - 1..start - 1 + length]);

    let bigstart = start as i64 + 100000000000000;
    let mut part2 = String::new();
    for i in bigstart - 1 .. bigstart - 1 + length as i64 {
        part2.push(char_at_pos(&initial_word, i));
    }
    println!("part2: {}", part2);
}
