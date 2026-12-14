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

fn process_mundane(grid: &[Vec<u8>]) -> ([i64; 6], u8) {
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
struct Conn([i64; 6]);

impl Conn {
    fn bits(&self) -> u8 {
        self.0.iter().rev().fold(0, |v, &d| v * 2 + (d >= 0) as u8)
    }

    fn char(&self) -> char {
        match self.bits() {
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
            33 => '╃', // n-w + s-e
            12 => '╄', // n-e + s-w
            63 => '╋',
            _ => unreachable!(),
        }
    }
}

const CONN0: [Conn; 2] = [Conn([-1, -1, -1, -1, -1, -1]), Conn([1, 1, 1, 1, 1, 1])];

#[derive(Debug)]
struct Room {
    name: char,
    recu: Vec<Vec<u8>>,
    mund: Vec<Vec<u8>>,
}

impl Room {
    fn parse(name: char, recu: &[&str], mund: Vec<Vec<u8>>, indices: &HashMap<char, u8>) -> Self {
        let recu = recu
            .iter()
            .map(|r| r.chars().map(|c| indices[&c]).collect())
            .collect();
        Room { name, recu, mund }
    }
}

#[derive(Debug)]
struct Workshop {
    rooms: Vec<Room>,
    main: usize,
}

type RawRoom<'a> = (char, Vec<&'a str>, Vec<Vec<u8>>);

impl Workshop {
    fn parse(room_indices: &HashMap<char, u8>, raw_rooms: Vec<RawRoom>) -> Self {
        let rooms = raw_rooms
            .into_iter()
            .map(|(name, rec, mund)| Room::parse(name, &rec, mund, room_indices))
            .collect();
        let main = room_indices[&'T'] as usize;
        Workshop { rooms, main }
    }

    fn print_room(&self, i: usize, conn_map: &[Conn]) {
        let room = &self.rooms[i];

        println!("Room {} '{}'", i, room.name);
        for row in room.mund.iter() {
            println!(
                "{}",
                row.iter()
                    .map(|&r| conn_map[r as usize].char())
                    .collect::<String>()
            );
        }
        println!();
    }
}

fn main() {
    let input = std::fs::read_to_string("input/day12m.txt").unwrap();
    let mut lines = input.lines();

    let mut room_indices = HashMap::new();
    let mut raw_rooms = Vec::new();
    let mut room_n = 0u8;
    while let Some(header) = lines.next() {
        let name = header.chars().nth(6).unwrap();
        lines.next();
        let recurse: Vec<_> = lines.by_ref().take_while(|l| !l.is_empty()).collect();
        let mundane: Vec<Vec<u8>> = lines
            .by_ref()
            .take_while(|l| !l.is_empty())
            .map(|r| r.bytes().map(|c| (c == b'.') as u8).collect())
            .collect();
        room_indices.insert(name, room_n);
        raw_rooms.push((name, recurse, mundane));
        lines.next();
        room_n += 1;
    }

    let ws = Workshop::parse(&room_indices, raw_rooms);
    for i in 0..ws.rooms.len() {
        ws.print_room(i, &CONN0);
    }
}
