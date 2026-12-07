use std::collections::{HashMap, HashSet};
use std::{fs, io};

type Graph = HashMap<i32, HashSet<i32>>;
type Point = (i32, i32);

const TARGET_1: Point = (47, 30);
const TARGET_2: Point = (29, 59);
const TARGET_3: Point = (56, 35);

fn main() -> io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt");
    let content = fs::read_to_string(path)?;
    let lines: Vec<&str> = content.trim().split_whitespace().collect();

    let nodes = create_nodes(&lines);
    println!("part 1 center id is {}", part1(&nodes));
    println!("part 2 coordinates are {:?}", part2(&nodes));
    Ok(())
}

// ---------- grafo ----------

fn add_link(nodes: &mut Graph, a: i32, b: i32) {
    if !nodes.contains_key(&a) {
        nodes.insert(a, HashSet::new());
    }
    nodes.get_mut(&a).unwrap().insert(b);
}

fn create_nodes(lines: &[&str]) -> Graph {
    let mut nodes: Graph = HashMap::new();

    for line in lines {
        let parts: Vec<&str> = line.split('-').collect();
        let key = parts[0].parse::<i32>().unwrap();

        for p in parts[1].split(',') {
            let other = p.parse::<i32>().unwrap();
            add_link(&mut nodes, key, other);
            add_link(&mut nodes, other, key);
        }
    }

    nodes
}

fn find_corners(nodes: &Graph) -> Vec<i32> {
    nodes
        .keys()
        .filter(|k| nodes[*k].len() == 2)
        .cloned()
        .collect()
}

fn bfs(nodes: &Graph, start: i32) -> HashMap<i32, i32> {
    let mut dist: HashMap<i32, i32> = HashMap::new();
    dist.insert(start, 0);

    let mut queue: Vec<i32> = vec![start];
    let mut i = 0;
    while i < queue.len() {
        let current = queue[i];
        i += 1;
        let d = dist[&current];

        for next in &nodes[&current] {
            if !dist.contains_key(next) {
                queue.push(*next);
                dist.insert(*next, d + 1);
            }
        }
    }

    dist
}

// ---------- parte 1 ----------

fn eccentricity(node: &i32, distances: &[HashMap<i32, i32>]) -> i32 {
    let mut ecc = 0;
    for d in distances {
        if d[node] > ecc {
            ecc = d[node];
        }
    }
    ecc
}

fn part1(nodes: &Graph) -> i32 {
    let distances: Vec<HashMap<i32, i32>> = find_corners(nodes)
        .iter()
        .map(|c| bfs(nodes, *c))
        .collect();

    let mut best = i32::MAX;
    let mut centers: Vec<i32> = Vec::new();

    for node in nodes.keys() {
        let ecc = eccentricity(node, &distances);
        if ecc < best {
            best = ecc;
            centers.clear();
            centers.push(*node);
        } else if ecc == best {
            centers.push(*node);
        }
    }

    centers[0]
}

// ---------- part 2 ----------

fn part2(nodes: &Graph) -> Point {
    let coords = build_coords(nodes);
    let (t, delta) = find_orientation(&coords);
    shift(transform(t, coords[&2026]), delta)
}

fn build_coords(nodes: &Graph) -> HashMap<i32, Point> {
    let corner = find_corners(nodes)[0];
    let dist = bfs(nodes, corner);

    let mut it = nodes[&corner].iter();
    let a = *it.next().unwrap();
    let b = *it.next().unwrap();

    let mut coords: HashMap<i32, Point> = HashMap::new();
    coords.insert(corner, (0, 0));
    coords.insert(a, (1, 0));
    coords.insert(b, (0, 1));

    let mut remaining: Vec<i32> = nodes
        .keys()
        .filter(|k| **k != corner && **k != a && **k != b)
        .cloned()
        .collect();
    remaining.sort_by(|x, y| dist[x].cmp(&dist[y]));

    for w in remaining {
        let parents = parents_of(nodes, &dist, w);

        let position = if parents.len() == 1 {
            place_on_edge(nodes, &dist, &coords, parents[0])
        } else {
            place_in_square(nodes, &dist, &coords, w, parents[0], parents[1])
        };

        coords.insert(w, position);
    }

    coords
}

fn parents_of(nodes: &Graph, dist: &HashMap<i32, i32>, w: i32) -> Vec<i32> {
    nodes[&w]
        .iter()
        .filter(|p| dist[*p] == dist[&w] - 1)
        .cloned()
        .collect()
}

// w is on the edge in the direction p -> u
fn place_on_edge(
    nodes: &Graph,
    dist: &HashMap<i32, i32>,
    coords: &HashMap<i32, Point>,
    u: i32,
) -> Point {
    let p = *nodes[&u]
        .iter()
        .find(|x| dist[*x] == dist[&u] - 1)
        .unwrap();

    let (ux, uy) = coords[&u];
    let (px, py) = coords[&p];
    (2 * ux - px, 2 * uy - py)
}

// w closes a squarw with v1, v2 and m: w = v1 + v2 - m
fn place_in_square(
    nodes: &Graph,
    dist: &HashMap<i32, i32>,
    coords: &HashMap<i32, Point>,
    w: i32,
    v1: i32,
    v2: i32,
) -> Point {
    let m = *nodes[&v1]
        .intersection(&nodes[&v2])
        .find(|x| dist[*x] == dist[&w] - 2)
        .unwrap();

    let (x1, y1) = coords[&v1];
    let (x2, y2) = coords[&v2];
    let (mx, my) = coords[&m];
    (x1 + x2 - mx, y1 + y2 - my)
}

fn find_orientation(coords: &HashMap<i32, Point>) -> (usize, Point) {
    for t in 0..8 {
        let p1 = transform(t, coords[&1]);
        let delta = (TARGET_1.0 - p1.0, TARGET_1.1 - p1.1);

        if shift(transform(t, coords[&2]), delta) == TARGET_2
            && shift(transform(t, coords[&3]), delta) == TARGET_3
        {
            return (t, delta);
        }
    }
    panic!("No orientation found");
}

fn shift(p: Point, delta: Point) -> Point {
    (p.0 + delta.0, p.1 + delta.1)
}

fn transform(t: usize, (x, y): Point) -> Point {
    match t {
        0 => (x, y),
        1 => (-x, y),
        2 => (x, -y),
        3 => (-x, -y),
        4 => (y, x),
        5 => (-y, x),
        6 => (y, -x),
        _ => (-y, -x),
    }
}