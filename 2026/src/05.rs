use std::collections::HashSet;
use std::error::Error;
use std::io;
use std::io::Read;

#[derive(Debug)]
enum Button {
    Append(u8),
    Mult(u8),
    Div(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let value = &value[1..value.len() - 1];
        match value {
            "oct" => return Button::Octal,
            "bksp" => return Button::Backspace,
            _ => (),
        }
        let bytes = value.as_bytes();
        if bytes[0] == b'*' {
            Button::Mult(bytes[1] - b'0')
        } else if bytes[0] == b'/' {
            Button::Div(bytes[1] - b'0')
        } else if bytes.len() > 1 {
            Button::Replace(bytes[0] - b'0', bytes[3] - b'0')
        } else {
            Button::Append(bytes[0] - b'0')
        }
    }
}

fn octal(mut n: i64) -> i64 {
    let mut p = 1;
    let mut res = 0;
    while n > 0 {
        res += p * (n & 7);
        n >>= 3;
        p *= 10;
    }
    res
}

fn replace(mut n: i64, a: i64, b: i64) -> i64 {
    if n == 0 && a == 0 {
        return b;
    }
    let mut p = 1;
    let mut res = 0;
    while n > 0 {
        let mut x = n % 10;
        if x == a {
            x = b
        };
        res += p * x;
        n /= 10;
        p *= 10;
    }
    res
}

impl Button {
    fn push(&self, display: i64) -> i64 {
        let res = match self {
            &Button::Append(a) => display * 10 + (a as i64),
            &Button::Mult(a) => display * (a as i64),
            &Button::Div(a) => display / (a as i64),
            &Button::Replace(a, b) => replace(display, a as i64, b as i64),
            Button::Octal => octal(display),
            Button::Backspace => display / 10,
        };
        if res > 9999 { display } else { res }
    }
}

#[derive(Debug)]
struct Buttons {
    pub buttons: Vec<Button>,
}

impl From<&str> for Buttons {
    fn from(value: &str) -> Self {
        Buttons {
            buttons: value.trim().split_whitespace().map(Button::from).collect(),
        }
    }
}

fn solve_01(input: &Buttons) -> i64 {
    let mut numbers: HashSet<i64> = HashSet::new();
    numbers.insert(0);
    for _ in 0..3 {
        let displays: Vec<_> = numbers.drain().collect();
        for display in displays {
            numbers.insert(display);
            for b in &input.buttons {
                numbers.insert(b.push(display));
            }
        }
    }
    numbers.iter().sum()
}

fn solve_02(input: &Buttons) -> i64 {
    let mut numbers: HashSet<i64> = HashSet::new();
    numbers.insert(0);
    let mut last = 1;
    loop {
        let displays: Vec<_> = numbers.drain().collect();
        for display in displays {
            numbers.insert(display);
            for b in &input.buttons {
                numbers.insert(b.push(display));
            }
        }
        if last == numbers.len() {
            break;
        }
        last = numbers.len();
    }
    numbers.iter().sum()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let buttons = buf.as_str().into();
    println!("Buttons {buttons:?}");
    println!("01: {}", solve_01(&buttons));
    println!("02: {}", solve_02(&buttons));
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
