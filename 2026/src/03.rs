use std::{
    error::Error,
    io::{self, Read},
};

struct Grid {
    data: Vec<Vec<bool>>,
    pub trees: Vec<(i64, i64)>,
}

impl From<&str> for Grid {
    fn from(value: &str) -> Self {
        let input = value.trim().as_bytes();
        let data: Vec<Vec<bool>> = input
            .split(|c| *c == b'\n')
            .map(|r| r.iter().map(|c| *c == b'#').collect())
            .collect();
        let trees = data
            .iter()
            .enumerate()
            .flat_map(|(i, r)| {
                r.iter()
                    .enumerate()
                    .filter_map(move |(j, b)| b.then_some((i as i64, j as i64)))
            })
            .collect();
        Self { data, trees }
    }
}

impl Grid {
    pub fn has_tree(&self, i: i64, j: i64) -> bool {
        self.data
            .get(i as usize)
            .and_then(|r| r.get(j as usize))
            .copied()
            .unwrap_or(false)
    }
}

fn solve_01(grid: &Grid) -> usize {
    let mut res = 0;
    let pos = &grid.trees;
    for (i, &a) in pos.iter().enumerate() {
        for &b in pos[i + 1..].iter().take_while(|b| a.0 == b.0) {
            let size = b.1 - a.1;
            if grid.has_tree(a.0 + size, a.1) && grid.has_tree(b.0 + size, b.1) {
                res += 1
            }
        }
    }
    res
}

fn solve_02(grid: &Grid) -> i64 {
    let mut res = 0;
    let pos = &grid.trees;
    for (i, &a) in pos.iter().enumerate() {
        for &b in &pos[i + 1..] {
            let v = (b.0 - a.0, b.1 - a.1);
            // On ne considère que le coin supérieur gauche
            if v.0 <= 0 || v.1 < 0 {
                continue;
            }
            if a.0 - v.1 < 0 {
                continue;
            }
            if grid.has_tree(a.0 - v.1, a.1 + v.0) && grid.has_tree(b.0 - v.1, b.1 + v.0) {
                res += 1
            }
        }
    }
    res
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let grid = (&buf as &str).into();
    println!("01: {}", solve_01(&grid));
    println!("02: {}", solve_02(&grid));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: [&str; 4] = [
        "#...#
.....
.....
.....
#...#",
        ".#..#
.....
.....
.#..#
.....
",
        ".....
.....
.##..
.##..
.....",
        "#.###
.##.#
##.##
.#.#.
.##.#",
    ];

    const EXAMPLE_2: [&str; 4] = [
        "#..#
.##.
.##.
#..#
",
        "#...#
.....
..#.#
.....
#.#.#
",
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        ".##..
.##.#
.....
#.##.
..##.",
    ];

    const EXAMPLE_5: [&str; 1] = ["#.#.#
.....
#.#.#
.....
#.#.#
"];

    const EXAMPLE_30: [&str; 1] = ["#####
#####
#####
#####
#####
"];

    #[test]
    fn example_01() {
        for ex in EXAMPLE_1 {
            assert_eq!(solve_01(&ex.into()), 1);
        }
        for ex in EXAMPLE_2 {
            assert_eq!(solve_01(&ex.into()), 2);
        }
        for ex in EXAMPLE_5 {
            assert_eq!(solve_01(&ex.into()), 5);
        }
        for ex in EXAMPLE_30 {
            assert_eq!(solve_01(&ex.into()), 30);
        }
    }

    const EXAMPLE_1_ROT: [&str; 4] = [
        "#...#
.....
.....
.....
#...#",
        ".#...
....#
.....
#....
...#.",
        "..#..
.....
#...#
.....
..#..",
        "....#..
.......
#......
.......
......#
.......
..#....",
    ];

    const EXAMPLE_6: [&str; 2] = [
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
    ];

    const EXAMPLE_5_ROT: [&str; 1] = ["#.###
.##.#
##.##
.#.#.
.##.#
"];

    const EXAMPLE_196: [&str; 1] = ["#######
#######
#######
#######
#######
#######
#######
"];

    #[test]
    fn example_02() {
        for ex in EXAMPLE_1_ROT {
            assert_eq!(solve_02(&ex.into()), 1);
        }
        for ex in EXAMPLE_6 {
            assert_eq!(solve_02(&ex.into()), 6);
        }
        for ex in EXAMPLE_5_ROT {
            assert_eq!(solve_02(&ex.into()), 5);
        }
        for ex in EXAMPLE_196 {
            assert_eq!(solve_02(&ex.into()), 196);
        }
    }
}
