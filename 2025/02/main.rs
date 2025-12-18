use std::collections::HashSet;
use std::env;
use std::fs;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum ParseInputError {
    BadInput,
    ParseInt(ParseIntError),
}

#[derive(Debug)]
struct Range {
    start: u64,
    end: u64,
}

fn next_invalid(v: u64, len: u32, m: u32) -> (u64, u32) {
    if v < 10 {
        return (11, 2);
    }
    if v >= u64::pow(10, len) {
        return next_invalid(v, len + 1, m);
    }
    if !len.is_multiple_of(m) {
        return next_invalid(v, len + (m - len % m), m);
    }
    let v = u64::max(v, u64::pow(10, len - 1));
    let pm = (u64::pow(10, len) - 1) / (u64::pow(10, len / m) - 1);
    let left = v / u64::pow(10, len / m * (m - 1));
    if left * pm < v {
        ((left + 1) * pm, len)
    } else {
        (left * pm, len)
    }
}

impl FromStr for Range {
    type Err = ParseInputError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((start, end)) = s.split_once('-') else {
            return Err(ParseInputError::BadInput);
        };
        let s = start.parse().map_err(ParseInputError::ParseInt)?;
        let e = end.parse().map_err(ParseInputError::ParseInt)?;
        Ok(Range { start: s, end: e })
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let mut count = 0;
    let mut invalids = HashSet::new();
    for r in contents
        .trim()
        .split(',')
        .map(|ligne| ligne.parse::<Range>().unwrap())
    {
        let (mut v, mut len) = next_invalid(r.start, 0, 2);
        while v <= r.end {
            invalids.insert(v);
            count += v;
            (v, len) = next_invalid(v + 1, len, 2);
        }
        for m in [3, 5, 7] {
            let (mut v, mut len) = next_invalid(r.start, 0, m);
            while v <= r.end {
                invalids.insert(v);
                (v, len) = next_invalid(v + 1, len, m);
            }
        }
    }
    println!("Part 1: {count}");
    println!("Part 2: {}", invalids.iter().sum::<u64>());
}
