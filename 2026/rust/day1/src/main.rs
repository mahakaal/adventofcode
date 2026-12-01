use std::{fs, io};
use std::collections::HashMap;
use std::io::BufRead;

fn main() -> io::Result<()>{
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt");
    let file = fs::File::open(path)?;
    let reader = io::BufReader::new(file);

    let mut frequency: HashMap<String, i64> = HashMap::new();

    for (i, line) in reader.lines().enumerate() {
        let line = line?;
        *frequency.entry(line).or_insert(0) += 1;
    }

    let mut sorted: Vec<(String, i64)> = frequency.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    let mut answer: i32 = 1;
    for i in 0..3 {
        let value: i32 = sorted[i].0.trim().parse().expect("Line is not a number");
        answer *= value;
    }
    println!("Most Frequent {answer}");

    answer = 1;
    for (key, _) in sorted.iter().rev().take(3) {
        let value: i32 = key.trim().parse().expect("Line is not a number");
        answer *= value;
    }
    println!("Least frequent {answer}");
    Ok(())
}
