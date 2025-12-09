use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::env;
use std::fs;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Vec3 {
    x: i64,
    y: i64,
    z: i64,
}

impl Vec3 {
    fn dist(self: &Self, other: &Self) -> i64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        dx * dx + dy * dy + dz * dz
    }
}

enum ParseInputError {
    Bad,
}

impl FromStr for Vec3 {
    type Err = ParseInputError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut it = s.split(',').filter_map(|n| n.parse::<i64>().ok());
        if let (Some(x), Some(y), Some(z)) = (it.next(), it.next(), it.next()) {
            Ok(Vec3 { x, y, z })
        } else {
            Err(ParseInputError::Bad)
        }
    }
}

struct UnionFind {
    uf: Vec<usize>,
    size: usize,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        Self {
            uf: (0..size).collect(),
            size: size
        }
    }
    fn union(self: &mut Self, i: usize, j: usize) {
        let i = self.find(i);
        let j = self.find(j);
        if i != j {
            self.size -= 1;
        }
        self.uf[i] = j;
    }

    fn find(self: &mut Self, i: usize) -> usize {
        if self.uf[i] == i {
            i
        } else {
            self.uf[i] = self.find(self.uf[i]);
            self.uf[i]
        }
    }

    fn flatten(self: &mut Self) {
        let len = self.uf.len();
        for i in 0..len {
            self.find(i);
        }
    }

    fn circuits_size(self: &Self) -> Vec<usize> {
        let len = self.uf.len();
        let mut res: Vec<usize> = vec![0;len];
        for i in 0..len {
            res[self.uf[i]] += 1;
        }
        res
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let junctions: Vec<Vec3> = contents.lines().filter_map(|l| l.parse().ok()).collect();

    let mut heap: BinaryHeap<(Reverse<i64>, usize, usize)> = BinaryHeap::new();
    for (i, u) in junctions.iter().enumerate() {
        for (j, v) in junctions.iter().enumerate() {
            if i < j {
                heap.push((Reverse(u.dist(v)), i, j));
            }
        }
    }

    let mut uf = UnionFind::new(junctions.len());

    for _ in 0..1000 {
        if let Some((_, i, j)) = heap.pop() {
            uf.union(i, j);
        }
    }

    uf.flatten();
    let mut cs = uf.circuits_size();
    cs.sort();
    cs.reverse();

    let part1: usize = cs.iter().take(3).product();

    let mut last = (0,0);
    while uf.size > 1 {
        if let Some((_, i, j)) = heap.pop() {
            uf.union(i, j);
            last = (i,j)
        }
    }

    let part2 = junctions[last.0].x * junctions[last.1].x;

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
