use std::{fs, io};
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt");
    let content = fs::read_to_string(path)?;
    let instruction_set: HashMap<char, i32> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)]);
    let weighted_input: Vec<(char, i32)> = content.trim().chars()
        .map(|c| (c, *instruction_set.get(&c).unwrap())).collect();

    println!("Part 1 distance is {}", part1(&weighted_input)?);
    println!("Part 2 distance is {}", part2(&weighted_input));
    Ok(())
}

fn calculate_distance(current: i32, next: i32) -> i32 {
    let mut distance = (next - current).rem_euclid(6);
    if distance == 0 {
        distance = 6;
    }

    distance
}

fn part1(input: &Vec<(char, i32)>) -> io::Result<i32> {
    let mut cur = 0;
    let mut result = 0;
    for c in input.iter() {
        result += calculate_distance(cur, c.1);
        cur = c.1;
    }

    Ok(result)
}

fn part2(input: &Vec<(char, i32)>) -> i32 {
    let mut counts = [0usize; 6];
    for &(_, w) in input.iter() {
        counts[w as usize] += 1;
    }

    let mut cur = 0;
    let mut result = 0;
    for _ in 0..input.len() {
        let mut best_candidate = 0;
        let mut best_candidate_distance = 0;
        for c in 0..6 {
            if counts[c as usize] > 0 {
                let distance = calculate_distance(cur, c);
                if distance > best_candidate_distance {
                    best_candidate = c;
                    best_candidate_distance = distance;
                }
            }
        }

        result += best_candidate_distance;
        counts[best_candidate as usize] -= 1;
        cur = best_candidate;
    }
    result
}