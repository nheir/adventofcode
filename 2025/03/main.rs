use std::env;
use std::fs;

fn voltage(s: &str) -> u32 {
    let mut m = 0;
    for (i, l) in s.chars().enumerate() {
        for (j, r) in s.chars().enumerate() {
            if i < j {
                m = u32::max(m, l.to_digit(10).unwrap() * 10 + r.to_digit(10).unwrap())
            }
        }
    }
    m
}

fn arg_max(vs: &[u64]) -> usize {
    let m = vs.iter().max().unwrap();
    vs.iter().enumerate().find(|&(_,v)| v == m).unwrap().0
}
fn static_friction(s: &str) -> u64 {
    let vals: Vec<u64> = s.chars().map(|c| c.to_digit(10).unwrap() as u64).collect();
    let mut pos = 0;
    let mut m = 0;
    for i in 0..12 {
        pos += arg_max(&vals[pos..(vals.len()-12 + i +1)]);
        m = m*10 + vals[pos];
        pos += 1;
    }
    m as u64
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let part1 = contents.trim().split('\n').map(voltage).sum::<u32>();
    let part2 = contents
        .trim()
        .split('\n')
        .map(static_friction)
        .sum::<u64>();
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
