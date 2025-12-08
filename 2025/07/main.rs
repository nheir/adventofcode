use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let lines: Vec<&str> = contents.lines().collect();
    let start = lines[0].find('S').unwrap();
    let steps = lines.iter().map(|l| {
        l.chars()
            .enumerate()
            .filter(|(_, c)| *c == '^')
            .map(|(i, _)| i)
    });
    let mut set = HashMap::from([(start,1)]);
    let mut part1 = 0;
    for v in steps {
        let v: Vec<_> = v.collect();
        let mut r = set.clone();
        for s in &v {
            if let Some(&v) = set.get(s) {
                r.insert(s - 1, match r.get(&(s-1)) {
                    Some(n) => n + v,
                    None => v
                });
                r.insert(s + 1, match r.get(&(s+1)) {
                    Some(n) => n + v,
                    None => v
                });
                part1 += 1;
            }
        }
        for s in v {
            r.remove(&s);
        }
        set = r;
    }
    let part2: u64 = set.values().sum();

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
