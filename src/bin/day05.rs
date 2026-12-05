use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
enum Button<'a> {
    Digit(i32),
    Multiply(i32),
    Divide(i32),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
}

use Button::*;

impl Button<'_> {
    fn parse(text: &str) -> Button<'_> {
        match text.chars().next().unwrap() {
            '*' => Multiply(text[1..].parse().unwrap()),
            '/' => Divide(text[1..].parse().unwrap()),
            'o' => Octal,
            'b' => Backspace,
            _ if text.len() == 1 => Digit(text.parse().unwrap()),
            _ => Replace(&text[0..1], &text[3..4]),
        }
    }

    fn press(self, display: i32) -> i32 {
        match self {
            Digit(digit) => 10 * display + digit,
            Multiply(factor) => display * factor,
            Divide(divisor) => display / divisor,
            Replace(old, new) => display.to_string().replace(old, new).parse().unwrap(),
            Octal => format!("{display:o}").parse().unwrap(),
            Backspace => display / 10,
        }
    }
}

fn next_reachable<'a>(
    old: impl Iterator<Item = &'a i32>,
    buttons: &Vec<Button<'_>>,
) -> HashSet<i32> {
    let mut new = HashSet::new();
    for &number in old {
        for button in buttons {
            let next = button.press(number);
            if next > 9999 {
                continue;
            }
            new.insert(next);
        }
    }
    new
}

fn main() {
    let input = std::fs::read_to_string("input/day05.txt").unwrap();
    let buttons: Vec<_> = input
        .split('[')
        .filter_map(|b| Some(Button::parse(&b[..b.find(']')?])))
        .collect();
    let mut reachable = HashSet::new();
    reachable.insert(0);
    let reachable1 = next_reachable(reachable.iter(), &buttons);
    let reachable2 = next_reachable(reachable1.iter(), &buttons);
    let reachable3 = next_reachable(reachable2.iter(), &buttons);
    reachable.extend(reachable2);
    reachable.extend(reachable1);
    reachable.extend(reachable3);
    let part1: i32 = reachable.iter().sum();
    println!("part1: {part1}");
    loop {
        let next = next_reachable(reachable.iter(), &buttons);
        if next.is_subset(&reachable) {
            break;
        }
        reachable.extend(next);
    }
    let part2: i32 = reachable.iter().sum();
    println!("part2: {part2}");
}
