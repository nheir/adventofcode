use std::collections::HashSet;
use std::env;
use std::fs;
use std::str::FromStr;

type State = u16;
type Button = u16;

#[derive(Debug)]
struct Machine {
    diagram: State,
    buttons: Vec<Button>,
    counters: Vec<i64>,
}

#[derive(Debug)]
struct Manual {
    machines: Vec<Machine>,
}

#[derive(Debug)]
enum ParseInputError {}

impl Machine {
    fn lazy_explore(self: &Self) -> usize {
        (0..(1 << self.buttons.len()))
            .map(|n: u16| {
                (0..self.buttons.len())
                    .filter(|i| ((n >> i) & 1) == 1)
                    .fold((self.diagram, 0), |(acc, count), i| {
                        (acc ^ self.buttons[i], count + 1)
                    })
            })
            .filter(|&(res, _)| res == 0)
            .map(|(_, count)| count)
            .min()
            .unwrap()
    }

    fn lazy_explore2(self: &Self) -> i64 {
        let max: i64 = self.counters.iter().sum();
        let mut rk = [0; 10];
        for (i, &v) in self.counters.iter().enumerate() {
            rk[i] = v;
        }
        let mut hm: Vec<([i64; 10], usize)> = Vec::new();
        hm.push(([0; 10], 0));
        for n in 1..=max {
            println!("{}/{} {}", n, max, hm.len());
            let mut loc: Vec<_> = Vec::new();
            loc.reserve(hm.len()*2);
            for &(k, p) in hm.iter() {
                for i in p..self.buttons.len() {
                    let mut k = k;
                    let button = self.buttons[i];
                    for i in (0..10).filter(|i| (button >> i) & 1 == 1) {
                        k[i] += 1;
                    }
                    if rk.iter().zip(k).all(|(&r, v)| r >= v) {
                        if k == rk {
                            println!(" Ok");
                            return n;
                        }
                        loc.push((k, i));
                    }
                }
            }
            hm = loc;
        }
        unreachable!()
    }
}

impl FromStr for Machine {
    type Err = ParseInputError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        let diagram = parts[0];
        let diagram: State = diagram
            .chars()
            .filter(|&c| c == '#' || c == '.')
            .enumerate()
            .fold(0, |acc, (i, c)| acc | if c == '#' { 1 << i } else { 0 });
        let buttons = &parts[1..parts.len() - 1];
        let buttons = buttons
            .iter()
            .map(|b| {
                b[1..b.len() - 1]
                    .split(',')
                    .map(|n| n.parse::<u8>().unwrap())
                    .fold(0, |acc, i| acc | (1 << i))
            })
            .collect();
        let counters = parts.last().unwrap();
        let counters = counters[1..counters.len() - 1]
            .split(',')
            .filter_map(|n| n.parse().ok())
            .collect();
        Ok(Machine {
            diagram,
            buttons,
            counters,
        })
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let manual = Manual {
        machines: contents
            .trim()
            .lines()
            .map(|l| l.parse().unwrap())
            .collect(),
    };
    println!("{:?}", manual);
    let part1: usize = manual.machines.iter().map(|m| m.lazy_explore()).sum();
    println!("Part 1: {part1}");
    let part2: i64 = manual.machines.iter().map(|m| m.lazy_explore2()).sum();
    println!("Part 2: {part2}");
}
