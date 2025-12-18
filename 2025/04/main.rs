use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read(file_path).expect("Should have been able to read the file");

    let mut grid: Vec<Vec<u8>> = contents
        .split(|&c| c == b'\n')
        .map(|l| l.to_vec())
        .filter(|v| !v.is_empty())
        .collect();

    let h = grid.len();
    let w = grid[0].len();

    let mut part1 = 0;
    for i in 0..h {
        for j in 0..w {
            if grid[i][j] != b'@' {
                continue;
            }
            let mut c = 0;
            for di in 0..3 {
                if di + i < 1 {
                    continue;
                }
                if di + i > h {
                    continue;
                }
                for dj in 0..3 {
                    if dj + j < 1 {
                        continue;
                    }
                    if dj + j > w {
                        continue;
                    }
                    if grid[di + i - 1][dj + j - 1] == b'@' {
                        c += 1;
                    }
                }
            }
            if c <= 4 {
                part1 += 1;
            }
        }
    }

    let mut part2 = 0;
    let mut once = true;
    while once {
        once = false;
        for i in 0..h {
            for j in 0..w {
                if grid[i][j] != b'@' {
                    continue;
                }
                let mut c = 0;
                for di in 0..3 {
                    if di + i < 1 {
                        continue;
                    }
                    if di + i > h {
                        continue;
                    }
                    for dj in 0..3 {
                        if dj + j < 1 {
                            continue;
                        }
                        if dj + j > w {
                            continue;
                        }
                        if grid[di + i - 1][dj + j - 1] == b'@' {
                            c += 1;
                        }
                    }
                }
                if c <= 4 {
                    once = true;
                    grid[i][j] = b'x';
                    part2 += 1;
                }
            }
        }
    }

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
