use std::{fs, io};
use std::collections::HashSet;

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Substitute(char, char),
    Oct,
    Bksp,
}
fn main() -> io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt");
    let content = fs::read_to_string(path)?;
    let input: Vec<Button> = content
        .trim()
        .split_whitespace()
        .map(|s| read(s))
        .collect();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
    Ok(())
}

fn read(instruction: &str) -> Button {
    let t = instruction.trim_matches(|c| c == '[' || c == ']');

    if t == "oct" {
        Button::Oct
    } else if t == "bksp" {
        Button::Bksp
    } else if t.contains("->") {
        let parti: Vec<&str> = t.split("->").collect();
        let from = parti[0].chars().next().unwrap();
        let to = parti[1].chars().next().unwrap();
        Button::Substitute(from, to)
    } else if t.starts_with('*') {
        Button::Multiply(t[1..].parse().unwrap())
    } else if t.starts_with('/') {
        Button::Divide(t[1..].parse().unwrap())
    } else {
        Button::Append(t.parse().unwrap())
    }
}

fn press(value: u64, button: &Button) -> u64 {
    match button {
        Button::Oct => format!("{:o}", value).parse().unwrap(),
        Button::Bksp => {
            let mut testo = value.to_string();
            testo.pop();
            if testo.is_empty() {
                0
            } else {
                testo.parse().unwrap()
            }
        }
        Button::Append(a) => {
            if value == 0 {
                *a
            } else {
                format!("{}{}", value, a).parse().unwrap()
            }
        }
        Button::Multiply(a) => value * a,
        Button::Divide(a) => value / a,
        Button::Substitute(from, to) => {
            let testo = value.to_string().replace(*from, &to.to_string());
            testo.parse().unwrap()
        }
    }
}

fn part1(input: &Vec<Button>) -> u64 {
    bsf(input, 3, u64::MAX)
}

fn part2(input: &Vec<Button>) -> u64 {
    bsf(input, u64::MAX, 9999)
}

fn bsf(input: &Vec<Button>, max_levels: u64, max_value: u64) -> u64 {
    let mut visited: HashSet<u64> = HashSet::new();
    visited.insert(0);
    let mut level: Vec<u64> = vec![0];

    for _ in 0..max_levels {
        if level.is_empty() {
            break;
        }
        let mut next: Vec<u64> = vec![];
        for v in &level {
            for button in input {
                let new = press(*v, button);
                if new > max_value {
                    continue;
                }
                if visited.insert(new) {
                    next.push(new);
                }
            }
        }
        level = next;
    }

    visited.iter().sum()
}