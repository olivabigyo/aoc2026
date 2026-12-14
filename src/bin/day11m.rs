#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum IntEx {
    NInf,
    Reg(i64),
    PInf,
}
use IntEx::*;

// Composition of multiple instruction restricted to maximally applicable interval.
// The bounds (out_lo, out_hi) are on the _output_ and are inclusive.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Subr {
    arg: i64,
    flip: bool,
    out_lo: IntEx,
    out_hi: IntEx,
}

impl Subr {
    fn base() -> Self {
        Subr {
            arg: 0,
            flip: false,
            out_lo: NInf,
            out_hi: PInf,
        }
    }

    #[allow(unused)]
    fn outputs(&self, val: i64) -> bool {
        self.out_lo <= Reg(val) && Reg(val) <= self.out_hi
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

    // Ignores cond!
    fn evalex(&self, val: IntEx) -> IntEx {
        match (self.flip, val) {
            (false, NInf) => NInf,
            (false, Reg(v)) => Reg(v + self.arg),
            (false, PInf) => PInf,
            (true, NInf) => PInf,
            (true, Reg(v)) => Reg(self.arg - v),
            (true, PInf) => NInf,
        }
    }

    // Ignores cond!
    fn eval_b(&self, subr: Subr) -> Subr {
        let (out_lo, out_hi) = match self.flip {
            false => (self.evalex(subr.out_lo), self.evalex(subr.out_hi)),
            true => (self.evalex(subr.out_hi), self.evalex(subr.out_lo)),
        };
        Subr {
            out_lo,
            out_hi,
            ..subr
        }
    }

    fn append_to(&self, subr: Subr) -> Vec<Subr> {
        let mut res = Vec::new();
        let narg = self.eval(subr.arg);
        let nflip = subr.flip ^ self.flip;
        match self.cond {
            NoCond => res.push(Subr {
                arg: narg,
                flip: nflip,
                ..self.eval_b(subr)
            }),
            Lt(b) => {
                if subr.out_lo < Reg(b) {
                    res.push(Subr {
                        arg: narg,
                        flip: nflip,
                        ..self.eval_b(Subr {
                            out_hi: subr.out_hi.min(Reg(b - 1)),
                            ..subr
                        })
                    });
                }
                if Reg(b) <= subr.out_hi {
                    res.push(Subr {
                        out_lo: subr.out_lo.max(Reg(b)),
                        ..subr
                    });
                }
            }
            Gt(b) => {
                if subr.out_hi > Reg(b) {
                    res.push(Subr {
                        arg: narg,
                        flip: nflip,
                        ..self.eval_b(Subr {
                            out_lo: subr.out_lo.max(Reg(b + 1)),
                            ..subr
                        })
                    });
                }
                if Reg(b) >= subr.out_lo {
                    res.push(Subr {
                        out_hi: subr.out_hi.min(Reg(b)),
                        ..subr
                    });
                }
            }
        }
        res
    }
}

fn main() {
    let input = std::fs::read_to_string("input/day11m.txt").unwrap();
    let instructions: Vec<_> = input.lines().map(Instr::parse).collect();

    let part1 = instructions.iter().fold(2026, |acc, inst| inst.eval(acc));
    println!("Part1: {}", part1);

    let subrs = instructions
        .iter()
        .fold(Vec::from([Subr::base()]), |subrs, inst| {
            dbg!(subrs.len());
            subrs
                .into_iter()
                .flat_map(|subr| inst.append_to(subr).into_iter())
                .collect()
        });
    let part2: i64 = subrs.iter().map(|subr| subr.outputs(2026) as i64).sum();
    println!("{:?}", part2);
}
