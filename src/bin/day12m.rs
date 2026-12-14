use std::collections::{HashMap, VecDeque};

struct Neigh {
    n: i32,
    r: i32,
    c: i32,
    d: u8,
}

impl Iterator for Neigh {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let mut r = None;
        while self.d < 4 && r.is_none() {
            self.d += 1;
            r = match self.d - 1 {
                0 => (self.c > 0).then(|| (self.r as usize, (self.c - 1) as usize)),
                1 => (self.r > 0).then(|| ((self.r - 1) as usize, self.c as usize)),
                2 => (self.c + 1 < self.n).then_some((self.r as usize, (self.c + 1) as usize)),
                3 => (self.r + 1 < self.n).then_some(((self.r + 1) as usize, self.c as usize)),
                _ => None,
            };
        }
        r
    }
}

fn neighs(n: usize, r: usize, c: usize) -> Neigh {
    Neigh {
        n: n as i32,
        r: r as i32,
        c: c as i32,
        d: 0,
    }
}

fn process_normal(grid: &[Vec<u8>]) -> ([i64; 6], u8) {
    let mut side_dists = [-2i64; 6];
    let n: usize = grid.len();
    assert!(n == grid[0].len());
    let m: usize = n / 2;
    assert!(n == 2 * m + 1);
    let we = (m, 0usize);
    let no = (0usize, m);
    let so = (n - 1, m);
    let es = (m, n - 1);

    let mut k = 0;
    for (start, dests) in [
        (we, &[no, es, so] as &[(usize, usize)]),
        (no, &[es, so]),
        (es, &[so]),
    ] {
        let mut dists = vec![vec![-1i64; n]; n];
        dists[start.0][start.1] = 0;
        let mut q = VecDeque::from([start]);
        while let Some((r, c)) = q.pop_front() {
            let d = dists[r][c] + 1;
            for (r, c) in neighs(n, r, c) {
                if grid[r][c] == b'#' || dists[r][c] >= 0 {
                    continue;
                }
                dists[r][c] = d;
                q.push_back((r, c));
            }
        }
        for &(r, c) in dests {
            side_dists[k] = dists[r][c];
            k += 1;
        }
    }
    let cvec = side_dists
        .iter()
        .enumerate()
        .map(|(i, &d)| if d >= 0 { 1 << i } else { 0 })
        .sum();
    (side_dists, cvec)
}

#[derive(Debug)]
struct Room {
    name: char,
    recurse: Vec<Vec<u8>>,
    // order: w-n, w-e, w-s, n-e, n-s, e-s
    // for bits in n_conn, bit 0 is w-n
    n_conn: u8,
    n_cost: [i64; 6],
}

impl Room {
    fn parse(name: char, rec: &[&str], norm: &[Vec<u8>], room_indices: &HashMap<char, u8>) -> Self {
        let (n_cost, n_conn) = process_normal(norm);
        let recurse = rec
            .iter()
            .map(|r| r.chars().map(|c| room_indices[&c]).collect())
            .collect();
        Room {
            name,
            recurse,
            n_conn,
            n_cost,
        }
    }

    // Represents connectivity of the normal mode
    fn char(&self) -> char {
        match self.n_conn {
            0 => ' ',
            1 => '┛',
            2 => '━',
            4 => '┓',
            8 => '┗',
            16 => '┃',
            32 => '┏',
            11 => '┻',
            21 => '┫',
            38 => '┳',
            56 => '┣',
            // The next two don't appear in real input, but do appear in test input.
            // Can't represent them properly with standard box-drawing characters.
            33 => '╃', // n-w + s-e
            12 => '╄', // n-e + s-w
            63 => '╋',
            _ => unreachable!(),
        }
    }
}

#[derive(Debug)]
struct Workshop {
    rooms: Vec<Room>,
}

type RawRoom<'a> = (char, Vec<&'a str>, Vec<Vec<u8>>);

impl Workshop {
    fn parse(room_indices: &HashMap<char, u8>, raw_rooms: &[RawRoom]) -> Self {
        let rooms = raw_rooms
            .iter()
            .map(|(name, rec, norm)| Room::parse(*name, rec, norm, room_indices))
            .collect();
        Workshop { rooms }
    }

    fn print_room(&self, i: usize) {
        let room = &self.rooms[i];
        println!(
            "Room {} '{}': {:06b} {:?}",
            i, room.name, room.n_conn, room.n_cost
        );
        for row in room.recurse.iter() {
            println!(
                "{}",
                row.iter()
                    .map(|&r| self.rooms[r as usize].char())
                    .collect::<String>()
            );
        }
        println!();
    }
}

fn main() {
    let input = std::fs::read_to_string("input/day12.txt").unwrap();
    let mut lines = input.lines();

    let mut room_indices = HashMap::new();
    let mut raw_rooms = Vec::new();
    let mut room_n = 0u8;
    while let Some(header) = lines.next() {
        let name = header.chars().nth(6).unwrap();
        lines.next();
        let recurse: Vec<_> = lines.by_ref().take_while(|l| !l.is_empty()).collect();
        let normal: Vec<Vec<u8>> = lines
            .by_ref()
            .take_while(|l| !l.is_empty())
            .map(|r| r.bytes().collect())
            .collect();
        room_indices.insert(name, room_n);
        raw_rooms.push((name, recurse, normal));
        lines.next();
        room_n += 1;
    }

    let ws = Workshop::parse(&room_indices, &raw_rooms);
    for i in 0..ws.rooms.len() {
        ws.print_room(i);
    }
}
