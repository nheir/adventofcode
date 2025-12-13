use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let blocks: Vec<&str> = contents.split("\n\n").collect();
    let sizes: Vec<usize> = blocks
        .iter()
        .take(6)
        .map(|s| s.chars().filter(|&c| c == '#').count())
        .collect();
    let prop: Vec<(usize, usize, usize)> = blocks[6]
        .trim()
        .lines()
        .map(|l| {
            let l = l.split_once(':').unwrap();
            let size: Vec<usize> = l.0.split('x').filter_map(|v| v.parse().ok()).collect();
            let counts: Vec<usize> =
                l.1.trim()
                    .split(' ')
                    .filter_map(|v| v.parse().ok())
                    .collect();
            let size = size[0] * size[1];
            let sup = counts.iter().zip(&sizes).map(|(a, _)| a * 9).sum();
            let inf = counts.iter().zip(&sizes).map(|(a, b)| a * b).sum();
            (size, inf, sup)
        })
        .collect();
    let part1 = prop.iter().filter(|(a, _, c)| a >= c).count();
    let count = prop.iter().filter(|(a, b, c)| a >= b && a < c).count();
    if count > 0 {
        println!("At least {} and need to be smarter for {:?} other trees", part1, count);
    } else {
        println!("Part 1: {part1}");
    }
}
