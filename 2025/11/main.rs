use std::collections::HashMap;
use std::env;
use std::fs;

fn explore<'a>(
    start: &'a str,
    end: &str,
    links: &HashMap<&'a str, Vec<&'a str>>,
    costs: &mut HashMap<&'a str, usize>,
) -> usize {
    if start == end {
        return 1;
    }
    if let Some(&v) = costs.get(start) {
        return v;
    }

    let res = links
        .get(start)
        .unwrap_or(&Vec::new())
        .iter()
        .map(|k| explore(k, end, &links, costs))
        .sum();
    costs.insert(start, res);
    res
}

fn explore2<'a>(
    start: &'a str,
    end: &str,
    links: &HashMap<&str, Vec<&'a str>>,
    costs: &mut HashMap<&'a str, (usize, usize, usize, usize)>,
) -> (usize, usize, usize, usize) {
    if start == end {
        return (1, 0, 0, 0);
    }
    if let Some(&v) = costs.get(start) {
        return v;
    }
    let (a, b, c, d) = links
        .get(start)
        .unwrap_or(&Vec::new())
        .iter()
        .map(|k| explore2(k, end, &links, costs))
        .fold((0, 0, 0, 0), |a, b| {
            (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3)
        });
    let res =    match start {
        "fft" => (0, a + b, 0, c + d),
        "dac" => (0, 0, a + c, b + d),
        _ => (a, b, c, d),
    };
    costs.insert(start, res);
    res
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let links: HashMap<&str, Vec<&str>> = contents
        .lines()
        .map(|l| {
            let (key, values) = l.split_once(':').unwrap();
            let values = values.trim().split_whitespace();
            (key, values.collect())
        })
        .collect();

    let mut costs: HashMap<&str, usize> = HashMap::new();

    let part1 = explore("you", "out", &links, &mut costs);
    println!("Part 1: {part1}");

    let mut costs: HashMap<_, _> = HashMap::new();
    let part2 = explore2("svr", "out", &links, &mut costs);
    println!("Part 2: {}", part2.3);
}
