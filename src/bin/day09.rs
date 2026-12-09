#[allow(unused)]
fn print_board(board: &[Vec<u8>]) {
    for line in board {
        println!("{}", str::from_utf8(&line).unwrap());
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Connects {
    Yes = 0,
    No = 1,
    Maybe = 2,
}
use Connects::*;

fn solve_some(board: &mut [Vec<u8>]) -> bool {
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

#[rustfmt::skip]
const OPTIONS: [&[u8]; 81] = [
    b"", b"", b"",
    b"", b"F", b"F",
    b"", b"F", b"F",

    b"", b"7", b"7",
    b"|", b"", b"|",
    b"|", b"7", b"|7",

    b"", b"7", b"7",
    b"|", b"F", b"|F",
    b"|", b"F7", b"|F7",


    b"", b"-", b"-",
    b"L", b"", b"L",
    b"L", b"-", b"-L",

    b"J", b"", b"J",
    b"", b"", b"",
    b"J", b"", b"J",

    b"J", b"-", b"-J",
    b"L", b"", b"L",
    b"LJ", b"-", b"-LJ",


    b"", b"-", b"-",
    b"L", b"F", b"FL",
    b"L", b"-F", b"-FL",

    b"J", b"7", b"7J",
    b"|", b"", b"|",
    b"|J", b"7", b"|7J",

    b"J", b"-7", b"-7J",
    b"|L", b"F", b"|FL",
    b"|LJ", b"-F7", b"|-F7LJ",
];

fn options_at(board: &[Vec<u8>], x: usize, y: usize) -> &'static [u8] {
    let top = match board[y - 1][x] {
        b'#' | b'-' | b'J' | b'L' => No,
        b'|' | b'F' | b'7' => Yes,
        _ => Maybe,
    } as usize;
    let left = match board[y][x - 1] {
        b'#' | b'|' | b'J' | b'7' => No,
        b'-' | b'L' | b'F' => Yes,
        _ => Maybe,
    } as usize;
    let right = match board[y][x + 1] {
        b'#' | b'|' | b'L' | b'F' => No,
        b'-' | b'7' | b'J' => Yes,
        _ => Maybe,
    } as usize;
    let bottom = match board[y + 1][x] {
        b'#' | b'-' | b'7' | b'F' => No,
        b'|' | b'L' | b'J' => Yes,
        _ => Maybe,
    } as usize;
    OPTIONS[top + 3 * left + 9 * right + 27 * bottom]
}

fn bad_loop(board: &[Vec<u8>], x: usize, y: usize, loop_len: usize) -> bool {
    enum Direction {
        Up,
        Left,
        Right,
        Down,
    }
    use Direction::*;
    let mut cx = x;
    let mut cy = y;
    let mut dir = match board[y][x] {
        b'|' | b'F' | b'7' => Down,
        b'-' | b'L' => Right,
        b'J' => Left,
        _ => unreachable!(),
    };
    let mut len = 0;
    loop {
        cx = (cx as isize
            + match dir {
                Up | Down => 0,
                Left => -1,
                Right => 1,
            }) as usize;
        cy = (cy as isize
            + match dir {
                Left | Right => 0,
                Up => -1,
                Down => 1,
            }) as usize;
        len += 1;
        if cx == x && cy == y {
            return len != loop_len;
        }
        dir = match dir {
            Up => match board[cy][cx] {
                b'|' => Up,
                b'F' => Right,
                b'7' => Left,
                _ => return false,
            },
            Left => match board[cy][cx] {
                b'-' => Left,
                b'F' => Down,
                b'L' => Up,
                _ => return false,
            },
            Right => match board[cy][cx] {
                b'-' => Right,
                b'7' => Down,
                b'J' => Up,
                _ => return false,
            },
            Down => match board[cy][cx] {
                b'|' => Down,
                b'L' => Right,
                b'J' => Left,
                _ => return false,
            },
        };
    }
}

fn solve_part2(board: &mut Vec<Vec<u8>>, loop_len: usize) -> bool {
    let Some((x, y, _)) = board
        .iter()
        .enumerate()
        .flat_map(|(y, l)| l.iter().enumerate().map(move |(x, c)| (x, y, c)))
        .find(|(_, _, c)| **c == b'.')
    else {
        return true;
    };
    let options = options_at(&board, x, y);
    if options.len() == 0 {
        return false;
    }
    'a: for &option in options {
        let mut clone = board.clone();
        clone[y][x] = option;
        if bad_loop(&clone, x, y, loop_len) {
            continue;
        }
        loop {
            let mut did_change = false;
            for i in 1..clone.len() - 1 {
                for j in 1..clone[0].len() - 1 {
                    if clone[i][j] != b'.' {
                        continue;
                    }
                    let opt = options_at(&clone, j, i);
                    if opt.len() == 0 {
                        continue 'a;
                    }
                    if opt.len() == 1 {
                        did_change = true;
                        clone[i][j] = opt[0];
                        if bad_loop(&clone, j, i, loop_len) {
                            continue 'a;
                        }
                    }
                }
            }
            if !did_change {
                break;
            }
        }
        if solve_part2(&mut clone, loop_len) {
            *board = clone;
            return true;
        }
    }
    false
}

fn time(board: &[Vec<u8>]) -> usize {
    board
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
        .sum()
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
    let part1 = time(&input);
    // print_board(&input);
    println!("part1: {part1}");
    let loop_len = input
        .iter()
        .flat_map(|l| l.iter())
        .filter(|&&c| c != b'#')
        .count();
    solve_part2(&mut input, loop_len);
    let part2 = time(&input);
    println!("part2: {part2}");
}
