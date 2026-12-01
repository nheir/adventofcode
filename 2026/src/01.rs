use std::{
    collections::HashMap,
    io::{self, Read},
};

fn parse_input(input: &str) -> HashMap<i64, usize> {
    let mut data = HashMap::new();
    for n in input.split_whitespace().map(|n| n.parse().unwrap()) {
        *data.entry(n).or_insert(0) += 1;
    }
    data
}

fn solve_01(input: &str) -> i64 {
    let data = parse_input(input);
    assert!(data.len() >= 3);
    let mut iter = data.into_iter();
    let mut p1 = iter.next().unwrap();
    let mut p2 = iter.next().unwrap();
    let mut p3 = iter.next().unwrap();
    if p1.1 > p2.1 {
        (p1, p2) = (p2, p1)
    }
    if p2.1 > p3.1 {
        (p2, p3) = (p3, p2)
    }
    if p1.1 > p2.1 {
        (p1, p2) = (p2, p1)
    }
    while let Some((k, v)) = iter.next() {
        if v > p1.1 {
            p1 = (k, v)
        }
        if p1.1 > p2.1 {
            (p1, p2) = (p2, p1)
        }
        if p2.1 > p3.1 {
            (p2, p3) = (p3, p2)
        }
    }
    p1.0 * p2.0 * p3.0
}

fn solve_02(input: &str) -> i64 {
    let data = parse_input(input);
    assert!(data.len() >= 3);
    let mut iter = data.into_iter();
    let mut p1 = iter.next().unwrap();
    let mut p2 = iter.next().unwrap();
    let mut p3 = iter.next().unwrap();
    if p1.1 < p2.1 {
        (p1, p2) = (p2, p1)
    }
    if p2.1 < p3.1 {
        (p2, p3) = (p3, p2)
    }
    if p1.1 < p2.1 {
        (p1, p2) = (p2, p1)
    }
    while let Some((k, v)) = iter.next() {
        if v < p1.1 {
            p1 = (k, v)
        }
        if p1.1 < p2.1 {
            (p1, p2) = (p2, p1)
        }
        if p2.1 < p3.1 {
            (p2, p3) = (p3, p2)
        }
    }
    p1.0 * p2.0 * p3.0
}

fn main() {
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .expect("erreur de lecture");
    println!("01: {}", solve_01(&buf));
    println!("02: {}", solve_02(&buf));
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn example_01() {
        assert_eq!(solve_01(EXAMPLE), 186276);
    }
    #[test]
    fn example_02() {
        assert_eq!(solve_02(EXAMPLE), 193050);
    }
}
