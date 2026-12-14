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
}

fn main() {
    let input = std::fs::read_to_string("input/day11m.txt").unwrap();
    let instructions: Vec<_> = input.lines().map(Instr::parse).collect();

    let part1 = instructions.iter().fold(2026, |acc, inst| inst.eval(acc));
    println!("Part1: {}", part1);
}
