use std::{fs, path::Path};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let input = Input::parse(&s);
    println!("{}", solve(&input));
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
    use crate::eight::{Input, solve};

    const TEST: &str = "Seed: abcde
Password start: 60
Password length: 8";
    #[test]
    fn test_solve() {
        let input = Input::parse(TEST);
        assert_eq!(solve(&input), "dceacbed".to_string());
    }
}
