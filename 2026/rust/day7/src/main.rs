use std::{fs, io};
use std::collections::HashMap;

struct Equation {
    coeffs: HashMap<String, f64>,
    rhs: (f64, f64),
}

fn main() -> io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt");
    let content = fs::read_to_string(path)?;
    let solved = solve(content.trim());

    println!("Part 1 {:?}", position("SHOVEL", &solved));
    println!("Part 2 {:?}", position("X", &solved));
    Ok(())
}

fn parse_coords(s: &str) -> (f64, f64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn to_equation(line: &str) -> Equation {
    let (node, rest) = line.trim().split_once(" is ").unwrap();
    let mut terms = vec![(node, 1.0)];
    let mut rhs = (0.0, 0.0);

    if let Some(coords) = rest.strip_prefix("at ") {
        rhs = parse_coords(coords);
    } else if let Some(names) = rest.strip_prefix("between ") {
        let (a, b) = names.split_once(" and ").unwrap();
        terms = vec![(node, 2.0), (a, -1.0), (b, -1.0)];
    } else {
        let (coords, other) = rest.split_once(" from ").unwrap();
        terms.push((other, -1.0));
        rhs = parse_coords(coords);
    }

    let mut coeffs = HashMap::new();
    for (name, c) in terms {
        *coeffs.entry(name.to_string()).or_insert(0.0) += c;
    }
    Equation { coeffs, rhs }
}

fn subtract(eq: &mut Equation, other: &Equation, factor: f64) {
    for (name, c) in &other.coeffs {
        *eq.coeffs.entry(name.clone()).or_insert(0.0) -= factor * c;
    }
    eq.coeffs.retain(|_, c| c.abs() > 1e-9);
    eq.rhs.0 -= factor * other.rhs.0;
    eq.rhs.1 -= factor * other.rhs.1;
}

fn solve(content: &str) -> HashMap<String, Equation> {
    let mut solved: HashMap<String, Equation> = HashMap::new();

    for line in content.lines() {
        let mut eq = to_equation(line);

        let known: Vec<String> = eq.coeffs.keys()
            .filter(|n| solved.contains_key(*n))
            .cloned()
            .collect();
        for name in known {
            if let Some(&factor) = eq.coeffs.get(&name) {
                subtract(&mut eq, &solved[&name], factor);
            }
        }

        let Some((pivot, p)) = eq.coeffs.iter().next().map(|(n, c)| (n.clone(), *c)) else {
            continue; // equazione ridondante
        };
        for c in eq.coeffs.values_mut() {
            *c /= p;
        }
        eq.rhs = (eq.rhs.0 / p, eq.rhs.1 / p);

        for other in solved.values_mut() {
            if let Some(&factor) = other.coeffs.get(&pivot) {
                subtract(other, &eq, factor);
            }
        }
        solved.insert(pivot, eq);
    }
    solved
}

fn position(name: &str, solved: &HashMap<String, Equation>) -> Option<(i64, i64)> {
    let eq = solved.get(name)?;
    if eq.coeffs.len() != 1 {
        return None; // dipende ancora da altre incognite
    }
    Some((eq.rhs.0.round() as i64, eq.rhs.1.round() as i64))
}