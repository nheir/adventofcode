use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let lines: Vec<&str> = contents.lines().collect();
    let values: Vec<Vec<u64>> = lines[..lines.len() - 1]
        .iter()
        .map(|&l| {
            l.split_whitespace()
                .map(|n| n.parse::<u64>().unwrap())
                .collect()
        })
        .collect();
    let operators: Vec<_> = lines.last().unwrap().split_whitespace().collect();

    let part1: u64 = operators.iter()
        .enumerate()
        .map(|(i, &op)| match op {
            "+" => values.iter().map(|vs| vs[i]).sum(),
            "*" => values.iter().map(|vs| vs[i]).product(),
            _ => 0,
        })
        .sum();

    let lines: Vec<Vec<char>> = lines
        .iter()
        .take(lines.len() - 1)
        .map(|l| l.chars().collect())
        .collect();
    let transpose: Vec<String> = (0..lines[0].len())
        .map(|i| lines.iter().map(|s| s[i]).collect())
        .collect();

    let values: Vec<_> = transpose.iter().map(|v| v.trim().parse::<u64>()).collect();
    let mut part2 = 0;
    let mut ops = operators.iter();
    let mut values = values.iter();
    while let Some(&op) = ops.next() {
        if op == "+" {
            let mut s = 0;
            while let Some(Ok(n)) = values.next() {
                s += n;
            }
            part2 += s;
        } else {
            let mut s = 1;
            while let Some(Ok(n)) = values.next() {
                s *= n;
            }
            part2 += s;
        }
    }

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
