#[derive(Debug, Clone, PartialEq, Eq)]
struct UnionFind {
    uf: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind {
            uf: (0..n).collect(),
        }
    }

    fn find(&mut self, elem: usize) -> usize {
        let mut r = elem;
        while self.uf[r] != r {
            r = self.uf[r]
        }
        let mut i = elem;
        while i != r {
            let i1 = self.uf[i];
            self.uf[i] = r;
            i = i1;
        }
        r
    }

    fn union(&mut self, a: usize, b: usize) {
        let a = self.find(a);
        let b = self.find(b);
        if a != b {
            self.uf[a] = b;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Board {
    rows: i32,
    cols: i32,
    b: Vec<Vec<u8>>,
    // Representation:
    // high nibble: set = that direction is determined
    // low nibble: set = connected in that direction
    // directions LSB: up, down, left, right
    // '#' == 1 (an invalid repr)
}

const DIRS: [(i32, i32, u8, u8); 4] = [(-1, 0, 0, 1), (1, 0, 1, 0), (0, -1, 2, 3), (0, 1, 3, 2)];

impl Board {
    fn parse(input: &str) -> Self {
        let b: Vec<Vec<u8>> = input
            .lines()
            .map(|l| {
                l.chars()
                    .map(|c| match c {
                        '#' => 1,
                        '.' => 0,
                        '|' => 0xf3,
                        '-' => 0xfc,
                        'F' => 0xfa,
                        '7' => 0xf6,
                        'L' => 0xf9,
                        'J' => 0xf5,
                        _ => unreachable!(),
                    })
                    .collect()
            })
            .collect();
        Board {
            rows: b.len() as i32,
            cols: b[0].len() as i32,
            b,
        }
    }

    #[allow(unused)]
    fn print(&self) {
        for r in &self.b {
            let l: String = r
                .iter()
                .map(|e| match e {
                    1 => '#',
                    0xf3 => '┃',
                    0xfc => '━',
                    0xfa => '┏',
                    0xf6 => '┓',
                    0xf9 => '┗',
                    0xf5 => '┛',
                    _ => '·',
                })
                .collect();
            println!("{l}");
        }
    }

    fn num_defined(&self) -> usize {
        self.b
            .iter()
            .flat_map(|r| r.iter())
            .map(|e| (e & 0xf0).count_ones() as usize)
            .sum()
    }

    fn cell(&self, row: i32, col: i32) -> u8 {
        self.b[row as usize][col as usize]
    }

    fn connection(&self, row: i32, col: i32, dir: u8) -> u8 {
        if row < 0 || row >= self.rows || col < 0 || col >= self.cols {
            return 0x10;
        }
        let e = self.cell(row, col);
        if e == 1 {
            return 0x10;
        }
        (e & (0x11 << dir)) >> dir
    }

    fn or_to_cell(&mut self, row: i32, col: i32, val: u8) {
        self.b[row as usize][col as usize] |= val;
    }

    fn set_connection(&mut self, row: i32, col: i32, dir: u8, conn: u8) {
        self.b[row as usize][col as usize] |= conn << dir;
    }

    fn connect_forced(&mut self) {
        for r in 0..self.rows {
            for c in 0..self.cols {
                let e = self.cell(r, c);
                if e == 1 {
                    continue;
                }
                for (dr, dc, dir, rdir) in DIRS {
                    if e & (0x11 << dir) != 0 {
                        continue;
                    }
                    let conn = self.connection(r + dr, c + dc, rdir);
                    if conn != 0 {
                        self.set_connection(r, c, dir, conn);
                    }
                }
                let e = self.cell(r, c);
                let conns = (e & 0xf0).count_ones();
                if conns == 3 {
                    let n = if (e & 0x0f).count_ones() < 2 {
                        (e ^ 0xf0) >> 4
                    } else {
                        0
                    };
                    self.or_to_cell(r, c, 0xf0 | n);
                }
                if conns == 2 {
                    match (e & 0x0f).count_ones() {
                        0 => self.or_to_cell(r, c, 0xf0 | ((e ^ 0xf0) >> 4)),
                        2 => self.or_to_cell(r, c, 0xf0),
                        _ => (),
                    }
                }
            }
        }
    }

    fn connect_all_forced(&mut self) {
        let mut conns = self.num_defined();
        loop {
            self.connect_forced();
            let conns1 = self.num_defined();
            if conns1 == conns {
                break;
            }
            conns = conns1;
        }
    }

    fn score(&self) -> i64 {
        fn tile_score(e: u8) -> i64 {
            match e {
                0xf3 => 2,
                0xfc => 3,
                0xfa => 5,
                0xf6 => 7,
                0xf9 => 11,
                0xf5 => 13,
                _ => 0,
            }
        }
        fn factor(r: i32, c: i32) -> i64 {
            1 + (r as i64) + 1000 * (c as i64)
        }
        let mut sum = 0;
        for r in 0..self.rows {
            for c in 0..self.cols {
                sum += factor(r, c) * tile_score(self.cell(r, c));
            }
        }
        sum
    }

    fn connect_all(&mut self) {
        let mut uf = UnionFind::new((self.rows * self.cols) as usize);
        let cols = self.cols;
        let n = |r, c| (r * cols + c) as usize;

        let mut conns = self.num_defined();
        loop {
            for r in 0..self.rows {
                for c in 0..self.cols {
                    if self.cell(r, c) == 1 {
                        continue;
                    }
                    for (dr, dc, dir, _) in DIRS {
                        if self.connection(r, c, dir) == 0x11 {
                            uf.union(n(r, c), n(r + dr, c + dc));
                        }
                    }
                }
            }

            for r in 0..self.rows {
                for c in 0..self.cols {
                    for (dr, dc, dir, _) in DIRS {
                        if self.cell(r, c) == 1 {
                            continue;
                        }
                        if self.connection(r, c, dir) == 0 {
                            if uf.find(n(r, c)) == uf.find(n(r + dr, c + dc)) {
                                self.set_connection(r, c, dir, 0x10);
                            }
                        }
                    }
                }
            }
            self.connect_all_forced();
            let conns1 = self.num_defined();
            if conns1 == conns {
                break;
            }
            conns = conns1;
        }
    }
}

fn main() {
    let input = std::fs::read_to_string("input/day09m.txt").unwrap();
    let mut board = Board::parse(&input);
    board.connect_all_forced();
    println!("part1: {}", board.score());

    board.connect_all();
    println!("part2: {}", board.score());
}
