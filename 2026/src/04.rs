use std::{
    error::Error,
    io::{self, Read},
};

fn program(barcode: &[u8]) -> usize {
    let mut pattern = vec![0; barcode.len()];
    'top: for size in 1..barcode.len() {
        pattern[..size].fill(0);
        for chunk in barcode.chunks(size) {
            for (i, &c) in chunk.iter().enumerate() {
                if c == b'?' {
                    continue;
                }
                if pattern[i] == 0 {
                    pattern[i] = c;
                } else if pattern[i] != c {
                    continue 'top;
                }
            }
        }
        return size;
    }
    barcode.len()
}

fn solve_01(barcodes: &str) -> usize {
    let mut res = 0;
    for barcode in barcodes.trim().split('\n') {
        res += program(barcode.as_bytes());
    }
    res
}

fn solve_02(input: &str) -> usize {
    let input: Vec<u8> = input
        .trim()
        .as_bytes()
        .iter()
        .filter(|&&c| c != b'\n')
        .copied()
        .collect();
    program(&input)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    println!("01: {}", solve_01(&buf));
    println!("02: {}", solve_02(&buf));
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
