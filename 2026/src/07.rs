use std::{
    collections::{HashMap, HashSet},
    error::Error,
    io::{self, Read},
};

#[derive(Debug, Clone, Copy)]
enum Position<'a> {
    Absolute(isize, isize),
    From(&'a str, isize, isize),
    Between(&'a str, &'a str),
}

#[derive(Debug)]
struct Locations<'a>(Vec<(&'a str, Position<'a>)>);

impl<'a> From<&'a str> for Locations<'a> {
    fn from(value: &'a str) -> Self {
        Locations(
            value
                .lines()
                .filter_map(|line| {
                    let mut items = line.split(' ');
                    let loc = items.next()?;
                    items.next();
                    let third = items.next()?;
                    if third == "between" {
                        Some((loc, Position::Between(items.next()?, items.skip(1).next()?)))
                    } else if third == "at" {
                        let pos = items.next()?;
                        let (left, right) = pos.split_once(',')?;
                        Some((
                            loc,
                            Position::Absolute(left.parse().ok()?, right.parse().ok()?),
                        ))
                    } else {
                        let (left, right) = third.split_once(',')?;
                        let from = items.skip(1).next()?;
                        Some((
                            loc,
                            Position::From(from, left.parse().ok()?, right.parse().ok()?),
                        ))
                    }
                })
                .collect(),
        )
    }
}

impl<'a> Locations<'a> {
    fn locate_all(
        &self,
    ) -> (
        HashMap<&'a str, (isize, isize)>,
        Option<(Vec<Vec<isize>>, Vec<Vec<isize>>, usize)>,
    ) {
        let mut cache = HashMap::new();
        let mut rules: Vec<_> = self.0.clone();
        while !rules.is_empty() {
            println!("{}", rules.len());
            let last = rules.len();
            let mut next = Vec::new();
            for (k, pos) in rules {
                match pos {
                    Position::Absolute(x, y) => {
                        cache.insert(k, (x, y));
                    }
                    Position::From(from, x, y) => {
                        if let Some((a, b)) = cache.get(k) {
                            cache.insert(from, (a - x, b - y));
                        } else if let Some((a, b)) = cache.get(from) {
                            cache.insert(k, (a + x, b + y));
                        } else {
                            next.push((k, pos));
                        }
                    }
                    Position::Between(a, b) => match (cache.get(k), cache.get(a), cache.get(b)) {
                        (None, Some((xa, ya)), Some((xb, yb))) => {
                            cache.insert(k, ((xa + xb) / 2, (ya + yb) / 2));
                        }
                        (Some((xk, yk)), Some((xa, ya)), None) => {
                            cache.insert(b, (2 * xk - xa, 2 * yk - ya));
                        }
                        (Some((xk, yk)), None, Some((xb, yb))) => {
                            cache.insert(a, (2 * xk - xb, 2 * yk - yb));
                        }
                        (Some(_), Some(_), Some(_)) => (),
                        _ => {
                            next.push((k, pos));
                        }
                    },
                }
            }
            rules = next;
            if rules.len() == last {
                let keys: HashSet<_> = rules
                    .iter()
                    .flat_map(|(k, pos)| match pos {
                        Position::Absolute(_, _) => vec![],
                        Position::From(from, _, _) => vec![*k, *from],
                        Position::Between(a, b) => vec![*k, *a, *b],
                    })
                    .collect();
                let keys: Vec<&str> = keys.into_iter().collect();
                let ids: HashMap<_, _> = keys.iter().enumerate().map(|(i, k)| (*k, i)).collect();
                let mut mat = vec![vec![0; keys.len()]; rules.len()];
                let mut ret = vec![vec![0; 2]; rules.len()];
                for (i, (k, pos)) in rules.iter().enumerate() {
                    let col = mat.get_mut(i).unwrap();
                    let ret = ret.get_mut(i).unwrap();
                    let &i = ids.get(k).unwrap();
                    match pos {
                        Position::From(from, x, y) => {
                            let &j = ids.get(from).unwrap();
                            col[i] = 1;
                            col[j] = -1;
                            ret[0] = *x;
                            ret[1] = *y;
                        }
                        Position::Between(a, b) => {
                            let &j = ids.get(a).unwrap();
                            let &k = ids.get(b).unwrap();
                            col[i] = 2;
                            col[j] = -1;
                            col[k] = -1;
                        }
                        _ => (),
                    }
                }
                for (id, key) in keys.iter().enumerate() {
                    if let Some(&(i, j)) = cache.get(key) {
                        mat.push(
                            (0..keys.len())
                                .map(|k| if k == id { 1 } else { 0 })
                                .collect(),
                        );
                        ret.push(vec![i, j]);
                    }
                }
                println!("{mat:?}");
                println!("{ret:?}");
                return (cache, Some((mat, ret, *ids.get("X").unwrap())));
            }
        }
        (cache, None)
    }
}

struct Equation {
    pub mat: Vec<Vec<isize>>,
    pub ret: Vec<Vec<isize>>,
}

impl Equation {
    fn step(&mut self) {
        let mut r = 0;
        let rules = self.mat.len();
        let keys = self.mat[0].len();
        for k in 0..keys {
            if let Some(i) = (0..rules)
                .filter(|i| self.mat[*i][k] != 0)
                .min_by_key(|i| self.mat[*i][k].abs())
            {
                for r in 0..rules {
                    if r == i {
                        continue;
                    }
                    if self.mat[r][k] == 0 {
                        continue;
                    }
                    for j in 0..keys {
                        self.mat[r][j] =
                            self.mat[r][j] * self.mat[i][k] - self.mat[r][k] * self.mat[i][j];
                    }
                    self.ret[r][0] =
                        self.ret[r][0] * self.mat[i][k] - self.mat[r][k] * self.ret[i][0];
                    self.ret[r][1] =
                        self.ret[r][1] * self.mat[i][k] - self.mat[r][k] * self.ret[i][1];
                }
            }
        }
    }
}


fn main() -> Result<(), Box<dyn Error>> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let loc: Locations = buf.as_str().into();
    let (loc, work) = loc.locate_all();
    println!("{loc:?}");
    println!("01: {:?}", loc.get("SHOVEL"));
    let (mat, ret, id) = work.unwrap();
    let mut eq = Equation { mat, ret };
    eq.step();
    // WIP, solved using sage from mat/ret
    println!(
        "{:?}",
        (0..eq.mat.len()).filter_map(|i| (eq.mat[i][id] != 0).then_some(&eq.mat[i])).collect::<Vec<_>>()
    );
    println!("{:?}", eq.ret);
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
