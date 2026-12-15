use std::convert::identity;

// Inclusive interval of ints
#[derive(Debug, Clone, PartialEq, Eq)]
struct Inter(i64, i64);

impl Inter {
    fn big(b: i64) -> Self {
        Inter(-b, b)
    }

    #[allow(unused)]
    fn contains(&self, val: i64) -> bool {
        self.0 <= val && val <= self.1
    }

    // Counts the number of elements in vals contained in the interval
    // vals must be sorted and deduped
    fn count(&self, vals: &Vec<i64>) -> usize {
        let lo = vals.binary_search(&self.0).map_or_else(identity, identity);
        let hi = vals.binary_search(&self.1).map_or_else(identity, |p| p + 1);
        hi - lo
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Cond {
    NoCond,
    Lt(i64),
    Gt(i64),
}
use Cond::*;

impl Cond {
    fn satisfy(&self, val: i64) -> bool {
        match self {
            NoCond => true,
            Lt(b) => val < *b,
            Gt(b) => val > *b,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Instr {
    arg: i64,
    flip: bool,
    cond: Cond,
}

impl Instr {
    fn parse(l: &str) -> Self {
        let w: Vec<_> = l.split_whitespace().collect();
        let (arg, flip) = match w[3].chars().next().unwrap() {
            '+' => (w[4].parse().unwrap(), false),
            '-' => (w[2].parse().unwrap(), true),
            _ => unreachable!(),
        };
        let cond = match (w.len() > 5).then(|| w[7].chars().next().unwrap()) {
            None => NoCond,
            Some('<') => Lt(w[8].parse().unwrap()),
            Some('>') => Gt(w[8].parse().unwrap()),
            _ => unreachable!(),
        };
        Instr { arg, flip, cond }
    }

    fn eval(&self, val: i64) -> i64 {
        if self.cond.satisfy(val) {
            if self.flip {
                self.arg - val
            } else {
                val + self.arg
            }
        } else {
            val
        }
    }

    fn evali(&self, Inter(lo, hi): Inter) -> Vec<Inter> {
        let mut res = Vec::new();
        let mut add = |l, h| {
            if l < h {
                res.push(Inter(l, h))
            } else {
                res.push(Inter(h, l))
            }
        };
        match self.cond {
            NoCond => add(self.eval(lo), self.eval(hi)),
            Lt(b) => {
                if lo < b {
                    add(self.eval(lo), self.eval(hi.min(b - 1)));
                }
                if b <= hi {
                    add(lo.max(b), hi);
                }
            }
            Gt(b) => {
                if hi > b {
                    add(self.eval(lo.max(b + 1)), self.eval(hi));
                }
                if b >= lo {
                    add(lo, hi.min(b));
                }
            }
        }
        res
    }

    fn preimage(&self, val: i64) -> Vec<i64> {
        let mut res = Vec::new();
        let rval = if self.flip {
            self.arg - val
        } else {
            val - self.arg
        };

        if self.cond.satisfy(rval) {
            res.push(rval);
        }
        if !self.cond.satisfy(val) {
            res.push(val);
        }
        res
    }
}

fn main() {
    let input = std::fs::read_to_string("input/day11m.txt").unwrap();
    let instructions: Vec<_> = input.lines().map(Instr::parse).collect();

    let part1 = instructions.iter().fold(2026, |acc, inst| inst.eval(acc));
    println!("Part1: {}", part1);

    let half = instructions.len() / 2;
    let half = if half > 4 { half - 4 } else { half };

    let big: i64 = instructions.iter().map(|inst| inst.arg.abs()).sum();
    let big = 3 * (big + 10000);

    let forward = instructions[..half]
        .iter()
        .fold(Vec::from([Inter::big(big)]), |inters, inst| {
            inters
                .into_iter()
                .flat_map(|inter| inst.evali(inter).into_iter())
                .collect()
        });
    dbg!(forward.len());

    let mut backward = instructions[half..]
        .iter()
        .rev()
        .fold(Vec::from([2026]), |vs, inst| {
            vs.into_iter()
                .flat_map(|v| inst.preimage(v).into_iter())
                .collect()
        });
    backward.sort();
    backward.dedup();
    dbg!(backward.len());

    let part2: usize = forward.iter().map(|inter| inter.count(&backward)).sum();
    println!("Part2: {}", part2);
}
