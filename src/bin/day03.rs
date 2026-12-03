use std::fs;

fn main() {
    let forest: Vec<Vec<bool>> = fs::read_to_string("input/day03.txt")
        .unwrap()
        .lines()
        .map(|l| l.chars().map(|c| c == '#').collect())
        .collect();
    let mut squares = 0;
    for d in 1..forest.len() {
        for i in 0..forest.len() - d {
            for j in 0..forest.len() - d {
                if forest[i][j] && forest[i + d][j] && forest[i][j + d] && forest[i + d][j + d] {
                    squares += 1;
                }
            }
        }
    }
    println!("{squares}");

    let mut squares2 = 0;
    for d in 1..forest.len() {
        for s in 0..d {
            for i in 0..forest.len() - d {
                for j in 0..forest.len() - d {
                    if forest[i][j + s]
                        && forest[i + d - s][j]
                        && forest[i + s][j + d]
                        && forest[i + d][j + d - s]
                    {
                        squares2 += 1;
                    }
                }
            }
        }
    }
    println!("{squares2}");
}
