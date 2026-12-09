#![allow(unused)]
fn print_board(board: &[Vec<u8>]) {
    for line in board {
        println!("{}", str::from_utf8(&line).unwrap());
    }
}

fn solve_some(board: &mut [Vec<u8>]) -> bool {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Connects {
        Yes,
        No,
        Maybe,
    }
    use Connects::*;
    let mut did_change = false;
    for y in 1..board.len() - 1 {
        for x in 1..board[0].len() - 1 {
            if board[y][x] != b'.' {
                continue;
            }
            let top = match board[y - 1][x] {
                b'#' | b'-' | b'J' | b'L' => No,
                b'|' | b'F' | b'7' => Yes,
                _ => Maybe,
            };
            let left = match board[y][x - 1] {
                b'#' | b'|' | b'J' | b'7' => No,
                b'-' | b'L' | b'F' => Yes,
                _ => Maybe,
            };
            let right = match board[y][x + 1] {
                b'#' | b'|' | b'L' | b'F' => No,
                b'-' | b'7' | b'J' => Yes,
                _ => Maybe,
            };
            let bottom = match board[y + 1][x] {
                b'#' | b'-' | b'7' | b'F' => No,
                b'|' | b'L' | b'J' => Yes,
                _ => Maybe,
            };
            let mut changed_this = true;
            if top == Yes && left == Yes {
                board[y][x] = b'J';
            } else if top == Yes && right == Yes {
                board[y][x] = b'L';
            } else if top == Yes && bottom == Yes {
                board[y][x] = b'|';
            } else if left == No && right == No {
                board[y][x] = b'|';
            } else if left == No && bottom == No {
                board[y][x] = b'L';
            } else if right == No && bottom == No {
                board[y][x] = b'J';
            } else if left == Yes && right == Yes {
                board[y][x] = b'-';
            } else if bottom == Yes && left == Yes {
                board[y][x] = b'7';
            } else if bottom == Yes && right == Yes {
                board[y][x] = b'F';
            } else if bottom == No && top == No {
                board[y][x] = b'-';
            } else if top == No && left == No {
                board[y][x] = b'F';
            } else if top == No && right == No {
                board[y][x] = b'7';
            } else {
                changed_this = false;
            }
            did_change |= changed_this;
        }
    }
    did_change
}

fn main() {
    let mut input: Vec<Vec<u8>> = std::fs::read_to_string("input/day09.txt")
        .unwrap()
        .lines()
        .map(Vec::from)
        .collect();
    input.insert(0, vec![b'#'; input[0].len()]);
    input.push(vec![b'#'; input[0].len()]);
    for line in &mut input {
        line.insert(0, b'#');
        line.push(b'#');
    }
    while solve_some(&mut input) {}
    let part1: usize = input
        .iter()
        .enumerate()
        .flat_map(|(i, l)| {
            l.iter().enumerate().map(move |(j, c)| {
                (match c {
                    b'|' => 2,
                    b'-' => 3,
                    b'F' => 5,
                    b'7' => 7,
                    b'L' => 11,
                    b'J' => 13,
                    _ => 0,
                }) * (i + 1000 * j - 1000)
            })
        })
        .sum();
    // print_board(&input);
    println!("part1: {part1}");
}
