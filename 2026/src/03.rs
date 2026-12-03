use std::{
    collections::HashSet,
    error::Error,
    io::{self, Read},
};

fn solve_01(input: &[&[u8]]) -> usize {
    let mut res = 0;
    let pos: Vec<Vec<_>> = input
        .iter()
        .map(|&r| {
            r.iter()
                .enumerate()
                .filter_map(|(i, c)| if *c == b'#' { Some(i) } else { None })
                .collect()
        })
        .collect();
    for (i, r) in pos.iter().enumerate() {
        for j in 0..r.len() {
            for k in j + 1..r.len() {
                let (j, k) = (r[j], r[k]);
                let size = k - j;
                if i + size < pos.len() && input[i + size][j] == b'#' && input[i + size][k] == b'#'
                {
                    res += 1
                }
            }
        }
    }
    res
}

fn solve_02(input: &[&[u8]]) -> i64 {
    let mut res = 0;
    let pos: Vec<(i64, i64)> = input
        .iter()
        .enumerate()
        .flat_map(|(i, &r)| {
            r.iter().enumerate().filter_map(move |(j, c)| {
                if *c == b'#' {
                    Some((i as i64, j as i64))
                } else {
                    None
                }
            })
        })
        .collect();
    for (k, &a) in pos.iter().enumerate() {
        for &b in &pos[k + 1..] {
            let v = (b.0 - a.0, b.1 - a.1);
            if v.0 <= 0 || v.1 < 0 {
                continue;
            }
            if a.0 - v.1 < 0 {
                continue;
            }
            if a.1 + v.0 >= input[0].len() as i64 {
                continue;
            }
            if b.1 + v.0 >= input[0].len() as i64 {
                continue;
            }
            if input[(a.0 - v.1) as usize][(a.1 + v.0) as usize] == b'#'
                && input[(b.0 - v.1) as usize][(b.1 + v.0) as usize] == b'#'
            {
                res += 1
            }
        }
    }
    res
}

fn parse_input(input: &str) -> Vec<&[u8]> {
    let input = input.trim().as_bytes();
    input.split(|c| *c == b'\n').collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let grid = parse_input(&buf);
    println!("01: {}", solve_01(&grid));
    println!("02: {}", solve_02(&grid));
    Ok(())
}

#[cfg(test)]
mod test {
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
            assert_eq!(solve_01(&parse_input(ex)), 1);
        }
        for ex in EXAMPLE_2 {
            assert_eq!(solve_01(&parse_input(ex)), 2);
        }
        for ex in EXAMPLE_5 {
            assert_eq!(solve_01(&parse_input(ex)), 5);
        }
        for ex in EXAMPLE_30 {
            assert_eq!(solve_01(&parse_input(ex)), 30);
        }
    }

    #[test]
    fn example_02() {}
}
