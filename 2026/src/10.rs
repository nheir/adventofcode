use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
    error::Error,
    io::{self, Read},
};

use Direction::*;

type Vec2 = (usize, usize);
#[derive(Debug, Clone, Copy)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}
impl Direction {
    fn step(self, (i, j): Vec2) -> Vec2 {
        match self {
            Left => (i, j - 1),
            Right => (i, j + 1),
            Up => (i - 1, j),
            Down => (i + 1, j),
        }
    }
}

struct Group {
    grid: Vec<Vec<u8>>,
    width: usize,
    height: usize,
    robots: Vec<Vec2>,
}
impl Group {
    fn from(data: &str) -> Self {
        let mut grid = data
            .lines()
            .map(|line| line.bytes().collect::<Vec<u8>>())
            .collect::<Vec<Vec<u8>>>();
        let height = grid.len();
        let width = grid[0].len();
        let mut robots = vec![];
        for i in 0..height {
            for j in 0..width {
                if grid[i][j] == b'@' {
                    grid[i][j] = b'.';
                    robots.push((i, j))
                }
            }
        }
        Group {
            grid,
            height,
            width,
            robots,
        }
    }

    fn dist_to_shelter(&self) -> Vec<Vec<usize>> {
        let mut dist = vec![vec![0; self.width]; self.height];
        let mut seen: HashSet<Vec2> = HashSet::new();
        let mut queue = VecDeque::new();
        for i in 0..self.height {
            for j in 0..self.width {
                if self.grid[i][j] == b'S' {
                    queue.push_front(((i, j), 0))
                }
            }
        }
        while let Some((pos, cost)) = queue.pop_back() {
            if seen.contains(&pos) {
                continue;
            }
            seen.insert(pos);
            if self.grid[pos.0][pos.1] == b'#' {
                continue;
            }
            dist[pos.0][pos.1] = cost;
            for d in [Left, Right, Up, Down] {
                queue.push_front((d.step(pos), cost + 1));
            }
        }
        dist
    }

    fn cost_part2(&self) -> usize {
        let dist = self.dist_to_shelter();
        let mut seen: HashSet<Vec<Vec2>> = HashSet::new();
        let mut queue = BinaryHeap::from([Reverse((0, (0, self.robots.clone())))]);
        while let Some(Reverse((_, (cost, poss)))) = queue.pop() {
            if seen.contains(&poss) {
                continue;
            }
            if poss.iter().all(|&(i, j)| self.grid[i][j] == b'S') {
                return cost;
            }
            seen.insert(poss.clone());
            for d in [Left, Right, Up, Down] {
                let next: Vec<Vec2> = poss
                    .iter()
                    .map(|p| match d.step(*p) {
                        (i, j) if self.grid[i][j] == b'#' => *p,
                        d => d,
                    })
                    .collect();
                if next != poss {
                    queue.push(Reverse((
                        cost + next.iter().map(|r| dist[r.0][r.1]).max().unwrap(),
                        (cost + 1, next),
                    )));
                }
            }
        }
        unreachable!("shelters unreachable")
    }

    fn cost_part1(&self) -> usize {
        let dist = self.dist_to_shelter();
        self.robots.iter().map(|r| dist[r.0][r.1]).sum()
    }
}
fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let groups = buf.split("\n\n").map(Group::from).collect::<Vec<Group>>();
    println!(
        "01: {}",
        groups.iter().map(Group::cost_part1).product::<usize>()
    );
    println!(
        "02: {}",
        groups.iter().map(Group::cost_part2).product::<usize>()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1() {}
    #[test]
    fn part_2() {}
}
