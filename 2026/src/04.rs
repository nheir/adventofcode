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
    for barcode in barcodes.lines() {
        res += program(barcode.as_bytes());
    }
    res
}

fn solve_02(input: &str) -> usize {
    let input: Vec<u8> = input.lines().flat_map(str::bytes).collect();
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
    const EXAMPLE_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn example_01() {
        assert_eq!(solve_01(EXAMPLE_1), 16);
    }

    #[test]
    fn example_01_per_line() {
        for (line, expected) in [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ] {
            assert_eq!(program(line.as_bytes()), expected, "{line}");
        }
    }

    const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn example_02() {
        assert_eq!(solve_02(EXAMPLE_2), 16);
    }
}
