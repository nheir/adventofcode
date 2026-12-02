use std::{
    error::Error,
    io::{self, Read},
    ops::Sub,
};

#[derive(Clone, Copy)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Instruction {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let inst = match value {
            'r' => Instruction::Red,
            'o' => Instruction::Orange,
            'y' => Instruction::Yellow,
            'g' => Instruction::Green,
            'b' => Instruction::Blue,
            'v' => Instruction::Violet,
            _ => return Err(()),
        };
        Ok(inst)
    }
}

impl Into<i64> for Instruction {
    fn into(self) -> i64 {
        match self {
            Instruction::Red => 0,
            Instruction::Orange => 1,
            Instruction::Yellow => 2,
            Instruction::Green => 3,
            Instruction::Blue => 4,
            Instruction::Violet => 5,
        }
    }
}

impl Sub for Instruction {
    type Output = i64;
    fn sub(self, rhs: Self) -> Self::Output {
        let lhs: Self::Output = self.into();
        let rhs: Self::Output = rhs.into();
        (lhs - rhs - 1).rem_euclid(6) + 1
    }
}

fn solve_01(input: &str) -> i64 {
    let mut start = Instruction::Red;
    let mut sum = 0;
    for inst in input
        .chars()
        .map_while(|c| TryInto::<Instruction>::try_into(c).ok())
    {
        sum += inst - start;
        start = inst;
    }
    sum
}

fn solve_02(input: &str) -> usize {
    let size = input.trim().len();
    let total = size * 6 - 5;
    for (i,&c) in ['o', 'y', 'g', 'b', 'v', 'r'].iter().enumerate() {
        if input.contains(c) {
            return total + i
        }
    }
    unreachable!()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    println!("01: {}", solve_01(&buf));
    println!("02: {}", solve_02(&buf));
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
