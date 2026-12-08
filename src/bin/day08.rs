fn main() {
    let input = std::fs::read_to_string("input/day08.txt").unwrap();
    let words: Vec<_> = input.split_whitespace().collect();
    let initial_word = words[1].to_string();
    let start: usize = words[4].parse().unwrap();
    let length: usize = words[7].parse().unwrap();

    let mut word = initial_word;
    let mut i = 1;
    while word.len() < start + length {
        word.extend(word[i - 1..i - 1 + i].to_string().chars().rev());
        i += 1;
    }
    println!("part1: {}", &word[start - 1..start - 1 + length]);
}
