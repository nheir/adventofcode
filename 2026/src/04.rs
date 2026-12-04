use std::{
    error::Error,
    io::{self, Read},
};

struct Barcodes {
    pub barcodes: Vec<Bar>,
}

struct Bar {
    bars: [u8; 6],
}

fn tab_to_u8(s: &[u8], b: u8) -> u8 {
    assert!(s.len() <= 8);
    s.iter()
        .enumerate()
        .filter(|&(_, &c)| c == b)
        .fold(0, |acc, (i, _)| acc | (1 << i))
}

impl From<&[u8]> for Bar {
    fn from(value: &[u8]) -> Self {
        Bar {
            bars: [
                tab_to_u8(value, b'r'),
                tab_to_u8(value, b'g'),
                tab_to_u8(value, b'b'),
                tab_to_u8(value, b'o'),
                tab_to_u8(value, b'y'),
                tab_to_u8(value, b'v'),
            ],
        }
    }
}

impl From<&str> for Barcodes {
    fn from(value: &str) -> Self {
        Barcodes {
            barcodes: value
                .trim()
                .split('\n')
                .map(|s| s.as_bytes().into())
                .collect(),
        }
    }
}

impl Bar {
    fn program(&self) -> usize {
        for i in 1..8 {
            let mut bars = [0; 6];
            for j in 0..6 {
                for _ in 0..8 {
                    bars[j] = bars[j] << i | self.bars[j];
                }
            }
            if bars
                .iter()
                .all(|&b| bars.iter().all(|&a| a == b || (a & b) == 0))
            {
                return i;
            }
        }
        8
    }
}

fn solve_01(barcodes: &Barcodes) -> usize {
    barcodes.barcodes.iter().map(Bar::program).sum()
}

fn solve_02(input: &[u8]) -> usize {
    let input: Vec<u8> = input.iter().filter(|&&c| c != b'\n').copied().collect();
    'top: for i in 1..input.len() {
        for k in 0..input.len() - i {
            if input[k] != b'?' && input[k + i] != b'?' && input[k] != input[k + i] {
                continue 'top;
            }
        }
        return i;
    }
    input.len()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let input = (&buf as &str).into();
    println!("01: {}", solve_01(&input));
    println!("02: {}", solve_02(&buf.as_bytes()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_01() {}

    #[test]
    fn example_02() {}
}
