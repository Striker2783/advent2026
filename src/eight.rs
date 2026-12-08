use std::{fs, path::Path};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let input = Input::parse(&s);
    println!("{}", solve(&input));
    println!("{}", solve2(&input));
}

fn solve(input: &Input) -> String {
    let mut s: Vec<_> = input.seed.bytes().collect();
    for i in 1.. {
        if s.len() > input.start + input.length {
            break;
        }
        let mut sub: Vec<_> = s[(i - 1)..(2 * i - 1)].iter().cloned().rev().collect();
        s.append(&mut sub);
    }
    s[(input.start - 1)..(input.start + input.length - 1)]
        .iter()
        .map(|b| char::from(*b))
        .collect()
}

fn solve2(input: &Input) -> String {
    let new_start = (input.start as u64) + 100000000000000;
    (new_start..(new_start + input.length as u64))
        .map(|n| get_character(&input.seed, n))
        .map(char::from)
        .collect()
}

fn get_character(seed: &str, n: u64) -> u8 {
    if n <= seed.len() as u64 {
        return seed.as_bytes()[n as usize - 1];
    }
    let n2 = n - seed.len() as u64;
    let t_i = (-1.0 + (1.0 + 8.0 * (n2 as f64)).sqrt()) / 2.0;
    let t_i = t_i.ceil() as u64;
    let t_n = (t_i * (t_i + 1)) / 2;
    let n_i = t_n - n2;
    get_character(seed, t_i + n_i)
}

#[derive(Debug)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
}
impl Input {
    fn parse(s: &str) -> Input {
        let v: Vec<_> = s.lines().map(|l| l.split(": ").nth(1).unwrap()).collect();
        Self {
            seed: v[0].to_string(),
            start: v[1].parse().unwrap(),
            length: v[2].parse().unwrap(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::eight::{Input, solve, solve2};

    const TEST: &str = "Seed: abcde
Password start: 60
Password length: 8";
    #[test]
    fn test_solve() {
        let input = Input::parse(TEST);
        assert_eq!(solve(&input), "dceacbed".to_string());
    }
    #[test]
    fn test_solve2() {
        let input = Input::parse(TEST);
        assert_eq!(solve2(&input), "edebcaac".to_string());
    }
}
