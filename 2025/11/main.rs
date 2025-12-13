use std::collections::HashMap;
use std::env;
use std::fs;

fn explore(start: &str, end: &str, links: &HashMap<&str, Vec<&str>>, mut costs: &mut HashMap<&str, usize>) -> usize {
    if start == end {
        return 1
    }
    if let Some(&v) = costs.get(start) {
        return v;
    }
    links.get(start).unwrap().iter().map(|k| explore(k, end, &links, &mut costs)).sum()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let links: HashMap<&str, Vec<&str>> = contents.lines().map(|l| {
        let (key, values) = l.split_once(':').unwrap();
        let values = values.trim().split_whitespace();
        (key, values.collect())
    }).collect();

    let mut costs: HashMap<&str, usize> = HashMap::new();
    
    let part1 = explore("you", "out", &links, &mut costs);
    println!("Part 1: {part1}");
    let part2 = 0;
    println!("Part 2: {part2}");
}
