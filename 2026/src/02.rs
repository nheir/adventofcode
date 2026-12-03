use std::{
    error::Error,
    io::{self, Read},
};

trait Instruction {
    fn steps_from(self, rhs: Self) -> i64;
}

impl Instruction for char {
    fn steps_from(self, rhs: Self) -> i64 {
        let i = "roygbv".find(self).unwrap();
        let j = "roygbv".find(rhs).unwrap();
        let diff = i as i64 - j as i64;
        if diff <= 0 {
            diff + 6
        } else {
            diff
        }
    }
}

fn solve_01(input: &str) -> i64 {
    let mut start = 'r';
    let mut sum = 0;
    for inst in input.chars() {
        sum += inst.steps_from(start);
        start = inst;
    }
    sum
}

fn solve_02(input: &str) -> i64 {
    let size = input.len() as i64;
    let total = size * 6 - 5;
    for (i, &c) in ['o', 'y', 'g', 'b', 'v', 'r'].iter().enumerate() {
        if input.contains(c) {
            return total + i as i64;
        }
    }
    unreachable!()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    println!("01: {}", solve_01(buf.trim()));
    println!("02: {}", solve_02(buf.trim()));
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE_1: &str = "roygbv";
    const EXAMPLE_2: &str = "vbgyor";
    const EXAMPLE_3: &str = "vvvvvv";

    #[test]
    fn example_01() {
        assert_eq!(solve_01(EXAMPLE_1), 11);
        assert_eq!(solve_01(EXAMPLE_2), 30);
        assert_eq!(solve_01(EXAMPLE_3), 35);
    }

    const EXAMPLE_4: &str = "rybryb";
    const EXAMPLE_5: &str = "vrvbvg";
    const EXAMPLE_6: &str = "groovyyoyo";
    const EXAMPLE_7: &str = "roygbvroygbvroygbv";

    #[test]
    fn example_02() {
        assert_eq!(solve_02(EXAMPLE_4), 32);
        assert_eq!(solve_02(EXAMPLE_5), 33);
        assert_eq!(solve_02(EXAMPLE_6), 55);
        assert_eq!(solve_02(EXAMPLE_7), 103);
    }
}
