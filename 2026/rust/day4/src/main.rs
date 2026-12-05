use std::{fs, io};

fn main() -> io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt");
    let content = fs::read_to_string(path)?;
    let input: Vec<Vec<char>> = content
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();
    let input2: Vec<char> = content
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input2));
    Ok(())
}

fn part1(input: &Vec<Vec<char>>) -> usize {
    let mut total = 0;
    for line in input {
        total += min_pattern_len(line);
    }
    total
}

fn part2(input: &Vec<char>) -> usize {
    min_pattern_len(&input)
}

fn min_pattern_len(line: &Vec<char>) -> usize {
    for p in 1..=line.len() {
        if pattern_fits(line, p) {
            return p;
        }
    }
    0 // empty line
}

fn pattern_fits(line: &Vec<char>, p: usize) -> bool {
    let mut slots = vec!['?'; p];
    for i in 0..line.len() {
        let ch = line[i];
        if ch == '?' {
            continue;
        }
        let c = i % p;
        if slots[c] == '?' {
            slots[c] = ch;
        } else if slots[c] != ch {
            return false;
        }
    }
    true
}