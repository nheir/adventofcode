use std::{
    collections::VecDeque,
    error::Error,
    io::{self, Read},
};

#[derive(Clone, Copy)]
struct State(u8);
#[derive(Debug, Clone, Copy)]
enum Direction {
    Left,
    Right,
    Above,
    Bellow,
}

use Direction::*;
impl Direction {
    fn to_usize(&self) -> usize {
        match self {
            Left => 0,
            Right => 1,
            Above => 2,
            Bellow => 3,
        }
    }
    fn opposite(&self) -> Self {
        match self {
            Left => Right,
            Right => Left,
            Above => Bellow,
            Bellow => Above,
        }
    }
    fn step(&self, (i, j): (usize, usize)) -> (usize, usize) {
        match self {
            Left => (i, j - 1),
            Right => (i, j + 1),
            Above => (i - 1, j),
            Bellow => (i + 1, j),
        }
    }
}
impl State {
    fn set_open(&mut self, d: Direction) -> bool {
        let dec: usize = d.to_usize();
        self.0 |= 1u8 << dec;
        let open = (!self.0) & 15;
        match open {
            0b1010 | 0b0101 | 0b0110 | 0b1001 | 0b1100 | 0b0011 => self.0 |= open << 4,
            _ => return false,
        }
        true
    }
    fn set_close(&mut self, d: Direction) -> bool {
        let dec: usize = d.to_usize() + 4;
        self.0 |= 1u8 << dec;
        let close = (!self.0 >> 4) & 15;
        match close {
            0b1010 | 0b0101 | 0b0110 | 0b1001 | 0b1100 | 0b0011 => self.0 |= close,
            _ => return false,
        }
        true
    }
    fn is_defined(&self) -> bool {
        (self.0 >> 4 | self.0) & 15 == 15
    }
    fn is_open(&self, d: Direction) -> bool {
        (self.0 >> d.to_usize()) & 1 == 1
    }
    fn is_close(&self, d: Direction) -> bool {
        (self.0 >> (d.to_usize() + 4)) & 1 == 1
    }
    fn is_known(&self, d: Direction) -> bool {
        self.is_open(d) || self.is_close(d)
    }
    fn known_count(&self) -> u32 {
        self.0.count_ones()
    }
    fn get_u8(&self) -> Option<u8> {
        match self.0 {
            0b01011010 => Some(b'F'),
            0b10100101 => Some(b'J'),
            0b10010110 => Some(b'L'),
            0b01101001 => Some(b'7'),
            0b00111100 => Some(b'|'),
            0b11000011 => Some(b'-'),
            0b11110000 => Some(b'#'),
            _ => None,
        }
    }
    fn follow(&self, d: Direction) -> Option<Direction> {
        match (self.0 & 15, d) {
            (0b1010, Right) => Some(Bellow),
            (0b1010, Bellow) => Some(Right),
            (0b0101, Left) => Some(Above),
            (0b0101, Above) => Some(Left),
            (0b0110, Right) => Some(Above),
            (0b0110, Above) => Some(Right),
            (0b1001, Left) => Some(Bellow),
            (0b1001, Bellow) => Some(Left),
            (0b1100, Bellow) => Some(Above),
            (0b1100, Above) => Some(Bellow),
            (0b0011, Left) => Some(Right),
            (0b0011, Right) => Some(Left),
            _ => None,
        }
    }
}
impl TryFrom<u8> for State {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'F' => Ok(State(0b01011010)),
            b'J' => Ok(State(0b10100101)),
            b'L' => Ok(State(0b10010110)),
            b'7' => Ok(State(0b01101001)),
            b'|' => Ok(State(0b00111100)),
            b'-' => Ok(State(0b11000011)),
            b'#' => Ok(State(0b11110000)),
            b'.' => Ok(State(0b00000000)),
            _ => Err(format!("Wrong byte: {value}")),
        }
    }
}

fn may_exclude_loop(grid: &[Vec<State>], i: usize, j: usize) -> Option<State> {
    let mut s = grid[i][j];
    if s.known_count() != 2 {
        return None;
    }
    let known_open = [Left, Right, Above, Bellow]
        .into_iter()
        .find(|d| s.is_open(*d))
        .unwrap();
    let mut cur_dir = known_open;
    let mut pos = (i, j);
    let endpoint = loop {
        pos = cur_dir.step(pos);
        let next = grid[pos.0][pos.1];
        if let Some(d) = next.follow(cur_dir.opposite()) {
            cur_dir = d;
        } else {
            break pos;
        }
    };
    let mut candidates = [Left, Right, Above, Bellow]
        .into_iter()
        .filter(|d| !s.is_known(*d));
    let candidates = (candidates.next().unwrap(), candidates.next().unwrap());
    let neigh = (candidates.0.step((i, j)), candidates.1.step((i, j)));
    if endpoint == neigh.0 {
        s.set_close(candidates.0);
        Some(s)
    } else if endpoint == neigh.1 {
        s.set_close(candidates.1);
        Some(s)
    } else {
        None
    }
}

fn print_grid(grid: &[Vec<State>]) {
    let height = grid.len();
    let width = grid[0].len();
    for i in 0..height {
        for j in 0..width {
            if let Some(c) = grid[i][j].get_u8() {
                print!("{}", char::from(c));
            } else {
                print!(".");
            }
        }
        println!("");
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let mut grid: Vec<Vec<State>> = buf
        .lines()
        .map(|l| l.bytes().filter_map(|c| c.try_into().ok()).collect())
        .collect();
    let height = grid.len();
    let width = grid[0].len();
    for i in 0..width {
        grid[0][i].set_close(Above);
        grid[height - 1][i].set_close(Bellow);
    }
    for i in 0..height {
        grid[i][0].set_close(Left);
        grid[i][width - 1].set_close(Right);
    }

    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    let mut candidates: VecDeque<(usize, usize)> = VecDeque::new();
    for i in 0..height {
        for j in 0..width {
            if grid[i][j].is_defined() {
                queue.push_back((i, j));
            }
        }
    }
    for i in 0..2 {
        loop {
            if i == 1 && queue.is_empty() {
                while let Some((i, j)) = candidates.back()
                    && grid[*i][*j].is_defined()
                {
                    candidates.pop_back();
                }
                for &(i, j) in &candidates {
                    if let Some(s) = may_exclude_loop(&grid, i, j) {
                        grid[i][j] = s;
                        queue.push_back((i, j));
                        break;
                    }
                }
            }
            let Some((i, j)) = queue.pop_back() else {
                break;
            };
            let s = grid[i][j];
            if j > 0 && !grid[i][j - 1].is_defined() {
                if s.is_close(Left) {
                    grid[i][j - 1].set_close(Right);
                } else {
                    grid[i][j - 1].set_open(Right);
                }
                if grid[i][j - 1].is_defined() {
                    queue.push_back((i, j - 1));
                } else if grid[i][j - 1].known_count() == 2 {
                    candidates.push_back((i, j - 1));
                }
            }
            if j < width - 1 && !grid[i][j + 1].is_defined() {
                if s.is_close(Right) {
                    grid[i][j + 1].set_close(Left);
                } else {
                    grid[i][j + 1].set_open(Left);
                }
                if grid[i][j + 1].is_defined() {
                    queue.push_back((i, j + 1));
                } else if grid[i][j + 1].known_count() == 2 {
                    candidates.push_back((i, j + 1));
                }
            }
            if i > 0 && !grid[i - 1][j].is_defined() {
                if s.is_close(Above) {
                    grid[i - 1][j].set_close(Bellow);
                } else {
                    grid[i - 1][j].set_open(Bellow);
                }
                if grid[i - 1][j].is_defined() {
                    queue.push_back((i - 1, j));
                } else if grid[i - 1][j].known_count() == 2 {
                    candidates.push_back((i - 1, j));
                }
            }
            if i < height - 1 && !grid[i + 1][j].is_defined() {
                if s.is_close(Bellow) {
                    grid[i + 1][j].set_close(Above);
                } else {
                    grid[i + 1][j].set_open(Above);
                }
                if grid[i + 1][j].is_defined() {
                    queue.push_back((i + 1, j));
                } else if grid[i + 1][j].known_count() == 2 {
                    candidates.push_back((i + 1, j));
                }
            }
        }
        let mut cost = 0;
        for i in 0..height {
            for j in 0..width {
                if let Some(c) = grid[i][j].get_u8() {
                    match c {
                        b'|' => cost += (i + j * 1000 + 1) * 2,
                        b'-' => cost += (i + j * 1000 + 1) * 3,
                        b'F' => cost += (i + j * 1000 + 1) * 5,
                        b'7' => cost += (i + j * 1000 + 1) * 7,
                        b'L' => cost += (i + j * 1000 + 1) * 11,
                        b'J' => cost += (i + j * 1000 + 1) * 13,
                        _ => (),
                    }
                }
            }
        }
        println!("0{}: {}", i+1, cost);
    }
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
