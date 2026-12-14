use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet},
};

struct Neigh {
    n: i32,  // size of the grid
    rp: i32, // row coord of the starting point on the double grid
    cp: i32, // col ...
    r0: i32, // cell coord left-or-above
    c0: i32,
    r1: i32, // cell coord right-or-below
    c1: i32,
    k: u8, // tick: 0..=6
}

impl Iterator for Neigh {
    // (target point, grid cell, conn index)
    type Item = ((i32, i32), (usize, usize), usize);

    fn next(&mut self) -> Option<Self::Item> {
        let mut r = None;
        while self.k < 6 {
            if self.k < 3 {
                if self.r0 < 0 || self.c0 < 0 {
                    self.k += 3;
                    continue;
                }
                let g = (self.r0 as usize, self.c0 as usize);
                r = match (self.rp % 2, self.k) {
                    (0, 0) => Some(((self.rp - 1, self.cp - 1), g, 2)),
                    (0, 1) => Some(((self.rp - 2, self.cp), g, 4)),
                    (0, 2) => Some(((self.rp - 1, self.cp + 1), g, 5)),
                    (1, 0) => Some(((self.rp + 1, self.cp - 1), g, 5)),
                    (1, 1) => Some(((self.rp, self.cp - 2), g, 1)),
                    (1, 2) => Some(((self.rp - 1, self.cp - 1), g, 3)),
                    _ => unreachable!(),
                };
            } else {
                if self.r1 >= self.n || self.c1 >= self.n {
                    self.k += 3;
                    continue;
                }
                let g = (self.r1 as usize, self.c1 as usize);
                r = match (self.rp % 2, self.k - 3) {
                    (0, 0) => Some(((self.rp + 1, self.cp + 1), g, 3)),
                    (0, 1) => Some(((self.rp + 2, self.cp), g, 4)),
                    (0, 2) => Some(((self.rp + 1, self.cp - 1), g, 0)),
                    (1, 0) => Some(((self.rp - 1, self.cp + 1), g, 0)),
                    (1, 1) => Some(((self.rp, self.cp + 2), g, 1)),
                    (1, 2) => Some(((self.rp + 1, self.cp + 1), g, 2)),
                    _ => unreachable!(),
                };
            }
            self.k += 1;
            break;
        }
        r
    }
}

// n: size of the grid, must be odd
// (rp, cp): row-column coordinate of a graph point in the 2x grid
//           must be on an edge (exactly one of the two is odd)
#[rustfmt::skip]
fn neighs(n: i32, rp: i32, cp: i32) -> Neigh {
    let (r1, c1) = (rp / 2, cp / 2);
    let (r0, c0) = match rp % 2 == 0 {
        true  => (r1 - 1, c1),
        false => (r1, c1 - 1),
    };
    Neigh { n, rp, cp, r0, c0, r1, c1, k: 0 }
}

fn update_dist(cur: &mut i64, new: i64) -> bool {
    if *cur < 0 || new < *cur {
        *cur = new;
        return true;
    }
    false
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DistP {
    dist: i64,
    p: (i32, i32),
}

impl Ord for DistP {
    #[rustfmt::skip]
    fn cmp(&self, other: &Self) -> Ordering {
        other.dist.cmp(&self.dist)
            .then_with(|| self.p.cmp(&other.p))
    }
}

impl PartialOrd for DistP {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compute_side_distances(grid: &[Vec<u8>], conns: &[Conn]) -> Conn {
    let mut side_dists = [-2i64; 6];
    let n = grid.len() as i32;
    assert!(grid.len() == grid[0].len());
    let we = (n, 0);
    let no = (0, n);
    let so = (2 * n, n);
    let es = (n, 2 * n);

    let mut k = 0;
    for (start, dests) in [
        (we, &[no, es, so] as &[(i32, i32)]),
        (no, &[es, so]),
        (es, &[so]),
    ] {
        let mut dists = vec![vec![-1i64; (2 * n + 1) as usize]; (2 * n + 1) as usize];
        dists[start.0 as usize][start.1 as usize] = 0;
        let mut q = BinaryHeap::from([DistP { dist: 0, p: start }]);
        let mut visited = HashSet::new();
        while let Some(DistP { dist: _, p }) = q.pop() {
            if !visited.insert(p) {
                continue;
            }
            let d = dists[p.0 as usize][p.1 as usize];
            for ((rp, cp), (rc, cc), c) in neighs(n, p.0, p.1) {
                let dd = conns[grid[rc][cc] as usize].0[c];
                if dd < 0 {
                    continue;
                }
                if update_dist(&mut dists[rp as usize][cp as usize], d + dd) {
                    q.push(DistP {
                        dist: d + dd,
                        p: (rp, cp),
                    })
                }
            }
        }
        for &(r, c) in dests {
            side_dists[k] = dists[r as usize][c as usize];
            k += 1;
        }
    }
    Conn(side_dists)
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

type Grid = Vec<Vec<u8>>;

#[derive(Debug)]
struct Room {
    name: char,
    recu: Grid,
    mund: Grid,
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
    conn_maps: Vec<Vec<Conn>>,
}

type RawRoom<'a> = (char, Vec<&'a str>, Vec<Vec<u8>>);

impl Workshop {
    fn parse(room_indices: &HashMap<char, u8>, raw_rooms: Vec<RawRoom>) -> Self {
        let rooms = raw_rooms
            .into_iter()
            .map(|(name, rec, mund)| Room::parse(name, &rec, mund, room_indices))
            .collect();
        let main = room_indices[&'T'] as usize;
        Workshop {
            rooms,
            main,
            conn_maps: Vec::from([Vec::from(CONN0)]),
        }
    }

    fn room(&self, i: usize, level: usize) -> &Grid {
        match level {
            0 => &self.rooms[i].mund,
            _ => &self.rooms[i].recu,
        }
    }

    #[allow(unused)]
    fn print_room(&self, i: usize, level: usize) {
        let name = self.rooms[i].name;
        let grid = self.room(i, level);
        let conn_map = &self.conn_maps[level];

        println!("Room {} '{}' {:?}", i, name, self.conn_maps[level + 1][i].0);
        for row in grid.iter() {
            println!(
                "{}",
                row.iter()
                    .map(|&r| conn_map[r as usize].char())
                    .collect::<String>()
            );
        }
        println!();
    }

    fn expand_level(&mut self) {
        let level = self.conn_maps.len() - 1;
        let conn_map = self.conn_maps.last().unwrap();
        let mut new_conn_map = Vec::new();
        for i in 0..self.rooms.len() {
            new_conn_map.push(compute_side_distances(self.room(i, level), conn_map));
        }
        self.conn_maps.push(new_conn_map);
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

    let mut ws = Workshop::parse(&room_indices, raw_rooms);
    for _ in 0..10 {
        ws.expand_level();
    }
    // for l in 0..10 {
    //     println!("Level {}", l);
    //     ws.print_room(ws.main, l);
    // }

    let part1 = ws.conn_maps[10][ws.main].0[1] - 1;
    println!("part1: {}", part1);
}
