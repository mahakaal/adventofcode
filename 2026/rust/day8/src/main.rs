use std::{fs, io};

struct PasswordGenerator {
    seed: String,
    start: u32,
    length: u32,
}

fn main() -> io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt");
    let content = fs::read_to_string(path)?;
    let lines = content.lines().collect::<Vec<&str>>();
    let password_generator: PasswordGenerator = PasswordGenerator {
        seed: lines.get(0).unwrap().split_once(": ").unwrap().1.to_string(),
        start: lines.get(1).unwrap().split_once(": ").unwrap().1.parse::<u32>().unwrap(),
        length: lines.last().unwrap().split_once(": ").unwrap().1.parse::<u32>().unwrap()
    };

    println!("Part 1: {}", part1(&password_generator));
    println!("Part 2: {}", part2(&password_generator));
    Ok(())
}

fn part1_iter(password_generator: &PasswordGenerator) -> String {
    let mut base: Vec<char> = password_generator.seed.chars().clone().collect();
    let seed_len = password_generator.seed.len() as u32;
    for i in 1..password_generator.length + password_generator.start + 8{
        let extract: String = base
            .iter()
            .skip(i as usize - 1)
            .take(i as usize)
            .collect();

        base.extend(extract.chars().rev());
    }

    base.iter()
        .skip(password_generator.start as usize - 1)
        .take(password_generator.length as usize)
        .collect::<String>()
}


fn char_at(seed: &[char], mut p: u64) -> char {
    let len = seed.len() as u64;

    while p >= len {
        let q = p - len; // removes the seed
        let i = (1 + (8 * q + 1).isqrt()) / 2; // where does each block start
        let k = q - i * (i - 1) / 2; // which block is q in, you want the biggest i with i(i-1)/2 ≤ q. solve it as a quadratic equation and round down
        p = 2 * i - 2 - k; // jump back
    }

    seed[p as usize]
}

fn part1(password_generator: &PasswordGenerator) -> String {
    let seed: Vec<char> = password_generator.seed.chars().collect();
    let start = password_generator.start as u64 - 1;
    let end = start + password_generator.length as u64;

    (start..end).map(|p| char_at(&seed, p)).collect()
}

fn part2(password_generator: &PasswordGenerator) -> String {
    let seed: Vec<char> = password_generator.seed.chars().collect();
    let start = 100000000000000 + password_generator.start as u64 - 1;
    let end = start + password_generator.length as u64;

    (start..end).map(|p| char_at(&seed, p)).collect()
}