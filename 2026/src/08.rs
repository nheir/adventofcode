use std::{
    error::Error,
    io::{self, Read},
};

fn solve_01(input: &str, pw_start: usize, pw_len: usize) -> String {
    let mut res = vec![-1; pw_start + pw_len];
    for i in 0..input.len() {
        res[i] = i as isize;
    }
    let mut start = input.len();
    let mut n = 1;
    while start < pw_start + pw_len {
        for i in 0..n {
            if start + n - i - 1 < res.len() {
                res[start + n - i - 1] = res[n + i - 1];
            }
        }
        start += n;
        n += 1;
    }
    println!("{res:?}");
    res[pw_start..pw_start + pw_len]
        .iter()
        .map(|i| input.chars().nth(*i as usize).unwrap())
        .collect()
}

fn solve_02(input: &str, pw_start: usize, pw_len: usize) -> String {
    let obj = pw_start + pw_len - input.len();
    let mut n = 1;
    while n * (n + 1) < obj * 2 {
        n += 1;
    }
    (0..pw_len)
        .map(|i| {
            let mut i = i + pw_start;
            let mut n = n;
            while i >= input.len() {
                while i < input.len() + n * (n - 1) / 2 {
                    n -= 1;
                }
                i = input.len() + n * (n + 1) / 2 - i - 1 + n - 1;
            }
            input.chars().nth(i).unwrap()
        })
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let mut lines = buf.lines();
    let seed = lines.next().ok_or("err")?.split(' ').last().ok_or("err")?;
    let pw_start: usize = lines
        .next()
        .ok_or("err")?
        .split(' ')
        .last()
        .ok_or("err")?
        .parse()?;
    let pw_len: usize = lines
        .next()
        .ok_or("err")?
        .split(' ')
        .last()
        .ok_or("err")?
        .parse()?;
    println!("01: {}", solve_01(seed, pw_start - 1, pw_len));
    println!(
        "02: {}",
        solve_02(seed, pw_start - 1 + 100000000000000, pw_len)
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1() {}
    #[test]
    fn part_2() {}
}
