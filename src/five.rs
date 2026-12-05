use std::{collections::HashSet, fs, path::Path};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let v = parse(&s);
    println!("{}", solve(&v, 3));
    println!("{}", solve2(&v));
}

fn parse(s: &str) -> Vec<Instruction> {
    s.split(' ').map(Instruction::parse).collect()
}

fn solve(v: &[Instruction], n: u64) -> u64 {
    let mut set = HashSet::new();
    fn recursive(n: u64, steps: u64, v: &[Instruction], set: &mut HashSet<u64>) {
        set.insert(n);
        if steps == 0 {
            return;
        }
        for a in v {
            let n_a = a.apply(n);
            recursive(n_a, steps - 1, v, set)
        }
    }
    recursive(0, n, v, &mut set);
    set.into_iter().sum()
}

fn solve2(v: &[Instruction]) -> u64 {
    let mut stack = Vec::new();
    stack.push(0u64);
    let mut set = HashSet::new();
    while let Some(n) = stack.pop() {
        for instruction in v {
            let n2 = instruction.apply(n);
            if n2 >= 10_000 {
                continue;
            }
            if set.contains(&n2) {
                continue;
            }
            set.insert(n2);
            stack.push(n2);
        }
    }
    set.into_iter().sum()
}

#[derive(Debug)]
enum Instruction {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}
impl Instruction {
    fn parse(s: &str) -> Self {
        let s = &s[1..(s.len() - 1)];
        if s.starts_with("/") {
            return Instruction::Divide(s.strip_prefix("/").unwrap().parse().unwrap());
        } else if s.starts_with("*") {
            return Instruction::Multiply(s.strip_prefix("*").unwrap().parse().unwrap());
        }
        if s == "oct" {
            return Instruction::Octal;
        } else if s == "bksp" {
            return Instruction::Backspace;
        } else if s.contains("->") {
            let mut v = s.split("->");
            return Instruction::Replace(
                v.next().unwrap().parse().unwrap(),
                v.next().unwrap().parse().unwrap(),
            );
        }
        Instruction::Append(s.parse().unwrap())
    }
    fn apply(&self, mut n: u64) -> u64 {
        match self {
            Instruction::Append(a) => n * 10 + a,
            Instruction::Multiply(a) => a * n,
            Instruction::Divide(a) => n / a,
            Instruction::Replace(a, b) => {
                let mut base10 = 1;
                while base10 <= n {
                    let dig = (n / base10) % 10;
                    if dig == *a {
                        n -= dig * base10;
                        n += *b * base10;
                    }
                    base10 *= 10;
                }
                if n == 0 && *a == 0 {
                    return *b;
                }
                n
            }
            Instruction::Octal => {
                let mut o = Vec::new();
                while n > 0 {
                    o.push(n % 8);
                    n /= 8;
                }
                o.into_iter().rev().fold(0, |acc, a| acc * 10 + a)
            }
            Instruction::Backspace => n / 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::five::{Instruction, parse, solve, solve2};

    const TEST: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    #[test]
    fn test_solve() {
        assert_eq!(solve(&parse(TEST), 3), 4268);
    }
    #[test]
    fn test_solve2() {
        assert_eq!(solve2(&parse(TEST)), 35332647);
    }
    #[test]
    fn test_apply() {
        assert_eq!(Instruction::Append(3).apply(0), 3);
        assert_eq!(Instruction::Append(3).apply(3), 33);
        assert_eq!(Instruction::Multiply(11).apply(0), 0);
        assert_eq!(Instruction::Multiply(11).apply(123), 1353);
        assert_eq!(Instruction::Divide(7).apply(118), 16);
        assert_eq!(Instruction::Divide(7).apply(16), 2);
        assert_eq!(Instruction::Replace(1, 8).apply(101), 808);
        assert_eq!(Instruction::Replace(0, 8).apply(0), 8);
        assert_eq!(Instruction::Replace(1, 9).apply(119), 999);
        assert_eq!(Instruction::Octal.apply(123), 173);
        assert_eq!(Instruction::Octal.apply(173), 255);
        assert_eq!(Instruction::Backspace.apply(26), 2);
        assert_eq!(Instruction::Backspace.apply(2), 0);
    }
}
