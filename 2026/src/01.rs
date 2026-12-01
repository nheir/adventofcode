use std::{
    collections::HashMap,
    error::Error,
    io::{self, Read},
    num::ParseIntError,
};

fn parse_input(input: &str) -> Result<Vec<(usize, i64)>, ParseIntError> {
    let mut data = HashMap::new();
    for n in input.split_whitespace() {
        *data.entry(n.parse()?).or_insert(0) += 1;
    }
    Ok(data.into_iter().map(|(k, v)| (v, k)).collect())
}

fn solve_01(input: &mut [(usize, i64)]) -> i64 {
    let last_elements = if input.len() <= 3 {
        input
    } else {
        input.select_nth_unstable(input.len() - 4).2
    };
    last_elements.iter().map(|v| v.1).product()
}

fn solve_02(input: &mut [(usize, i64)]) -> i64 {
    let first_elements = if input.len() <= 3 {
        input
    } else {
        input.select_nth_unstable(3).0
    };
    first_elements.iter().map(|v| v.1).product()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let mut occurences = parse_input(&buf)?;
    println!("01: {}", solve_01(&mut occurences));
    println!("02: {}", solve_02(&mut occurences));
    Ok(())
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
        let mut occurences = parse_input(EXAMPLE).unwrap();
        assert_eq!(solve_01(&mut occurences), 186276);
    }
    #[test]
    fn example_02() {
        let mut occurences = parse_input(EXAMPLE).unwrap();
        assert_eq!(solve_02(&mut occurences), 193050);
    }
}
