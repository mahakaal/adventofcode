use std::{fs, io};
use std::cmp::min;

fn main() -> io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt");
    let content = fs::read_to_string(path)?;
    let input: Vec<Vec<char>> = content
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    println!("part 1: {:?}", part1(&input));
    println!("part 2: {:?}", part2(&input));

    Ok(())
}

fn part1(input: &Vec<Vec<char>>) ->i32 {
    let (cols, rows, mut result): (i32, i32, i32) =
        (input.get(0).expect("empty").len() as i32, input.len() as i32, 0);

    for i in 0..rows {
        for j in 0..cols {
            if input[i as usize][j as usize] != '#' {
                continue;
            }

            for k in 1..min(rows - i, cols - j) {
                if input[i as usize][(j + k) as usize] == '#'
                    && input[(i + k) as usize][j as usize] == '#'
                    && input[(i + k) as usize][(j + k) as usize] == '#' {
                    result += 1;
                }
            }
        }
    }

    result
}

fn is_hash(input: &Vec<Vec<char>>, x: i32, y: i32) -> bool {
    if x < 0 || y < 0 || y >= input.len() as i32 || x >= input[0].len() as i32 {
        return false;
    }
    input[y as usize][x as usize] == '#'
}

fn part2(input: &Vec<Vec<char>>) -> i32 {
    let (cols, rows, mut result): (i32, i32, i32) =
    (input.get(0).expect("empty").len() as i32, input.len() as i32, 0);

    for y in 0..rows {
        for x in 0..cols {
            if !is_hash(input, x, y) {
                continue;
            }
            for dx in 1..cols {
                for dy in 0..rows {
                    if is_hash(input, x + dx, y + dy)
                        && is_hash(input, x + dx - dy, y + dy + dx)
                        && is_hash(input, x - dy, y + dx)
                    {
                        result += 1;
                    }
                }
            }
        }
    }

    result
}