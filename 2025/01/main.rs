use std::env;
use std::fs;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug)]
enum Rotate {
    Left(i32),
    Right(i32),
}

#[derive(Debug, PartialEq)]
enum ParseRotateError {
    BadLen,
    BadType,
    ParseInt(ParseIntError),
}

impl FromStr for Rotate {
    type Err = ParseRotateError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((dir, num)) = s.split_at_checked(1) else {
            return Err(ParseRotateError::BadLen);
        };
        let num = match num.parse() {
            Ok(v) => v,
            Err(e) => return Err(ParseRotateError::ParseInt(e)),
        };
        match dir {
            "L" => Ok(Rotate::Left(num)),
            "R" => Ok(Rotate::Right(num)),
            _ => return Err(ParseRotateError::BadType),
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let (_, count, click) = contents
        .split('\n')
        .filter_map(|ligne| ligne.parse::<Rotate>().ok())
        .map(|r| match r {
            Rotate::Left(v) => (v % 100, v / 100),
            Rotate::Right(v) => (-v % 100, v / 100),
        })
        .fold((50, 0, 0), |(pos, count, click), (offset, round)| {
            let dst = pos + offset;
            (
                (dst + 100) % 100,
                count + if dst % 100 == 0 { 1 } else { 0 },
                click
                    + round
                    + if (dst <= 0 && pos > 0) || dst >= 100 {
                        1
                    } else {
                        0
                    },
            )
        });
    println!("Part 1: {count}");
    println!("Part 2: {click}");
}
