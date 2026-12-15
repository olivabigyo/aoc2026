use std::{collections::HashMap, ptr::swap};

fn gcd(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    if b == 0 {
        return a;
    }
    while a != 0 {
        if a < b {
            unsafe { swap(&mut a, &mut b) };
        }
        a %= b;
    }
    b
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Equation {
    m: HashMap<String, i64>,
}

impl Equation {
    fn from(pairs: &[(&str, i64)]) -> Self {
        Equation {
            m: HashMap::from_iter(pairs.iter().map(|(s, v)| (s.to_string(), *v))),
        }
    }

    fn parse(l: &str) -> Self {
        let w: Vec<_> = l.split([' ', ',']).collect();
        if w[2] == "at" {
            Self::from(&[
                (w[0], -1),
                ("x", w[3].parse().unwrap()),
                ("y", w[4].parse().unwrap()),
            ])
        } else if w[4] == "from" {
            Self::from(&[
                (w[0], -1),
                (w[5], 1),
                ("x", w[2].parse().unwrap()),
                ("y", w[3].parse().unwrap()),
            ])
        } else {
            // between
            Self::from(&[(w[0], -2), (w[3], 1), (w[5], 1)])
        }
    }

    fn vars(&self) -> Vec<String> {
        self.m
            .keys()
            .filter(|v| *v != "x" && *v != "y")
            .cloned()
            .collect()
    }

    fn coeff(&self, x: &str) -> i64 {
        *self.m.get(x).unwrap_or(&0)
    }

    fn simplify(&mut self) {
        self.m.retain(|_, v| *v != 0);
        let d = self.m.values().cloned().fold(0, gcd);
        self.m.values_mut().for_each(|v| *v /= d);
    }

    fn reduce(&mut self, b: &Self, x0: &str) {
        let mb = -self.coeff(x0);
        if mb == 0 {
            return;
        }
        let ma = b.coeff(x0);
        for (x, c) in self.m.iter_mut() {
            *c *= ma;
            *c += mb * b.coeff(x);
        }
        for (x, c) in b.m.iter() {
            if self.m.contains_key(x) {
                continue;
            }
            self.m.insert(x.clone(), mb * c);
        }
        self.simplify();
    }
}

fn eliminate(eqs: &mut Vec<Equation>) -> HashMap<String, (i64, i64)> {
    let mut res = HashMap::new();
    while let Some(eq) = eqs.pop() {
        let xs = eq.vars();
        let x = match xs.len() {
            0 => {
                assert!(eq.m.is_empty());
                continue;
            }
            1 => {
                let x = xs[0].clone();
                let c = -eq.coeff(&x);
                // It seems that the input is broken and some things don't end up on integer coordinates
                if c.abs() == 1 {
                    res.insert(x.clone(), (eq.coeff("x") / c, eq.coeff("y") / c));
                }
                x
            }
            _ => {
                let x = xs.iter().find(|x| *x != "SHOVEL" && *x != "X").unwrap();
                x.clone()
            }
        };
        eqs.iter_mut().for_each(|e| e.reduce(&eq, &x));
    }
    res
}

fn main() {
    let input = std::fs::read_to_string("input/day07.txt").unwrap();
    let mut eqs: Vec<_> = input.lines().map(Equation::parse).collect();

    let ans = eliminate(&mut eqs);
    let shovel = ans.get("SHOVEL").unwrap();
    println!("part1: {},{}", shovel.0, shovel.1);

    let x = ans.get("X").unwrap();
    println!("part2: {},{}", x.0, x.1);
}
