use std::env;
use std::fs;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum ParseInputError {
    BadInput,
    ParseInt(ParseIntError),
}

#[derive(Debug, Clone, Copy)]
struct Range {
    start: u64,
    end: u64,
}

#[derive(Debug, Clone)]
struct RangeSet {
    set: Vec<Range>,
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

impl Range {
    fn intersect(self: &Self, other: &Self) -> bool {
        self.start <= other.end && other.start <= self.end
    }
}

impl RangeSet {
    fn insert(self: Self, r: Range) -> RangeSet {
        let mut res: Vec<Range> = Vec::new();
        let left = self.set.iter().filter(|&s| !r.intersect(s));
        let right = self.set.iter().filter(|&s| r.intersect(s));
        for &s in left {
            res.push(s);
        }
        res.push(right.fold(r, |acc, r| Range {
            start: u64::min(acc.start, r.start),
            end: u64::max(acc.end, r.end)
        }));
        RangeSet { set: res }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let (ranges, availables) = contents.split_once("\n\n").unwrap();
    let ranges: Vec<Range> = ranges
        .trim()
        .split('\n')
        .map(|ligne| ligne.parse::<Range>().unwrap())
        .collect();
    let availables = availables
        .trim()
        .split('\n')
        .map(|l| l.parse::<u64>().unwrap());
    let part1 = availables
        .filter(|&v| ranges.iter().any(|r| r.start <= v && v <= r.end))
        .count();
    let part2: u64 = ranges.iter().fold(RangeSet { set: Vec::new() }, |acc, r| acc.insert(*r)).set.iter().map(|r| r.end - r.start + 1).sum();
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
