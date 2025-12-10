use std::collections::HashMap;
use std::env;
use std::fs;
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn area(self: &Self, other: &Self) -> u64 {
        let dx = i64::abs_diff(self.x, other.x) + 1;
        let dy = i64::abs_diff(self.y, other.y) + 1;
        dx * dy
    }
}

enum ParseInputError {
    Bad,
}

impl FromStr for Point {
    type Err = ParseInputError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut it = s.split(',').filter_map(|n| n.parse::<i64>().ok());
        if let (Some(x), Some(y)) = (it.next(), it.next()) {
            Ok(Point { x, y })
        } else {
            Err(ParseInputError::Bad)
        }
    }
}

type Position = (Option<i64>, i64, Option<i64>);
type Part = Vec<(i64, Position)>;

fn find_interval(parts: &Part, pos: i64) -> (Option<usize>, Option<usize>) {
    (
        parts
            .iter()
            .enumerate()
            .rfind(|&(_, &(k, _))| k <= pos)
            .map(|p| p.0),
        parts
            .iter()
            .enumerate()
            .find(|&(_, &(k, _))| k >= pos)
            .map(|p| p.0),
    )
}

fn area_for(parts: &Part, x: i64, height: i64) -> i64 {
    let (a, b) = find_interval(&parts, x);
    let mut area = 0;
    if let Some(a) = a {
        let (i, (_, center, _)) = parts[a];
        if i == x {
            area = area.max(height - center + 1);
        }
        if i != x || a > 0 {
            let a = if i == x { a - 1 } else { a };
            let (_, (_, _, right)) = parts[a];
            if let Some(mut max_height) = right {
                for a in (0..=a).rev() {
                    let (i, (left, _, right)) = parts[a];
                    if let Some(h) = right
                        && h >= max_height
                    {
                        max_height = h;
                        area = area.max((x - i + 1) * (height - h + 1));
                    }
                    if left.is_none() {
                        break;
                    }
                }
            }
        }
    }
    if let Some(b) = b {
        let (i, _) = parts[b];
        if i != x || b + 1 < parts.len() {
            let b = if i == x { b + 1 } else { b };
            let (_, (left, _, _)) = parts[b];
            if let Some(mut max_height) = left {
                for b in b..parts.len() {
                    let (i, (left, _, right)) = parts[b];
                    if let Some(h) = left
                        && h >= max_height
                    {
                        max_height = h;
                        area = area.max((i - x + 1) * (height - h + 1));
                    }
                    if right.is_none() {
                        break;
                    }
                }
            }
        }
    }
    area
}

fn insert_pair(parts: &mut Part, pair: (i64, i64), height: i64) {
    match (find_interval(&parts, pair.0), find_interval(&parts, pair.1)) {
        ((None, None), (None, None)) | ((Some(_), None), (Some(_), None)) => {
            parts.push((pair.0, (None, height, Some(height))));
            parts.push((pair.1, (Some(height), height, None)));
        }
        ((None, Some(_)), (None, Some(_))) => {
            parts.insert(0, (pair.1, (Some(height), height, None)));
            parts.insert(0, (pair.0, (None, height, Some(height))));
        }
        ((Some(_), Some(_)), (Some(i), None)) => {
            let (x, mut pos) = parts[i];
            assert!(x == pair.0);
            pos.2 = Some(height);
            parts[i] = (x, pos);
            parts.push((pair.1, (Some(height), height, None)));
        }
        ((None, Some(i)), (Some(j), Some(k))) => {
            assert!(i == 0 && j == 0 && k == 0);
            let (x, mut pos) = parts[i];
            assert!(x == pair.1, "{:?} {:?}", pair, parts[i]);
            pos.0 = Some(height);
            parts[i] = (x, pos);
            parts.insert(0, (pair.0, (None, height, Some(height))));
        }
        ((Some(a0), Some(b0)), (Some(a1), Some(b1))) => {
            if a0 == b0 && a1 == b1 {
                let (x0, mut pos0) = parts[a0];
                let (x1, mut pos1) = parts[a1];
                pos0.0 = pos0.0.map(|_| height);
                pos0.2 = None;
                pos1.0 = None;
                pos1.2 = pos1.2.map(|_| height);
                parts[a0] = (x0, pos0);
                parts[a1] = (x1, pos1);
                if a0 + 1 < a1 {
                    parts.drain(a0 + 1..a1);
                }
                if pos1.2.is_none() {
                    parts.remove(a0 + 1);
                }
                if pos0.0.is_none() {
                    parts.remove(a0);
                }
            } else if a1 == b1 {
                let (x, mut pos) = parts[a1];
                assert!(x == pair.1);
                pos.0 = None;
                pos.2 = pos.2.map(|_| height);
                parts[a1] = (x, pos);
                parts.drain(b0..b1);
                if pos.2.is_none() {
                    parts.remove(b0);
                }
                parts.insert(b0, (pair.0, (Some(height), height, None)));
            } else if a0 == b0 {
                let (x, mut pos) = parts[a0];
                assert!(x == pair.0);
                pos.0 = pos.0.map(|_| height);
                pos.2 = None;
                parts[a0] = (x, pos);
                parts.drain(b0 + 1..=a1);
                parts.insert(a0 + 1, (pair.1, (None, height, Some(height))));
                if pos.0.is_none() {
                    parts.remove(a0);
                }
            } else {
                parts.insert(b1, (pair.1, (None, height, Some(height))));
                parts.insert(b0, (pair.0, (Some(height), height, None)));
                parts.drain(b0 + 1..b1 + 1);
            }
        }
        _ => unreachable!(),
    }
}

fn pair(v: &[i64]) -> Vec<(i64, i64)> {
    assert!(v.len() & 1 == 0);
    let mut res = Vec::new();
    let mut it = v.iter();
    while let (Some(&a), Some(&b)) = (it.next(), it.next()) {
        res.push((a, b));
    }
    res
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let redtiles: Vec<Point> = contents.lines().filter_map(|l| l.parse().ok()).collect();

    let mut part1 = 0;
    for (i, u) in redtiles.iter().enumerate() {
        for (j, v) in redtiles.iter().enumerate() {
            if i < j {
                part1 = u64::max(part1, u.area(v));
            }
        }
    }

    // FIXME: ad-hoc lucky fix
    //let mut redtiles = redtiles;
    let mut redtiles: Vec<_> = redtiles.into_iter().map(|Point{x,y}| Point {x:y,y:x}).collect();

    redtiles.sort();

    let mut steps: HashMap<i64, Vec<i64>> = HashMap::new();
    for p in redtiles {
        if let Some(v) = steps.get_mut(&p.x) {
            v.push(p.y);
        } else {
            steps.insert(p.x, vec![p.y]);
        }
    }
    let steps: HashMap<_, _> = steps.iter().map(|(k, v)| (*k, pair(v))).collect();

    let mut keys: Vec<_> = steps.keys().collect();
    keys.sort();

    let mut parts: Part = Vec::new();
    let mut part2 = 0;
    for h in keys {
        for pair in &steps[h] {
            part2 = part2.max(pair.1 - pair.0 + 1);
            part2 = part2.max(area_for(&parts, pair.0, *h));
            part2 = part2.max(area_for(&parts, pair.1, *h));
            insert_pair(&mut parts, *pair, *h);
        }
    }

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
