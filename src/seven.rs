use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    path::Path,
};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let v = parse(&s);

    let r1 = solve(&v);
    println!("{},{}", r1.0, r1.1);
    let r2 = solve2(&v);
    println!("{},{}", r2.0, r2.1);
}

fn solve(v: &[(String, Instruction)]) -> (i32, i32) {
    let mut positions = HashMap::new();
    let mut queue = VecDeque::new();
    v.iter().for_each(|p| queue.push_back(p.clone()));

    while let Some((id, instruction)) = queue.pop_front() {
        if positions.contains_key(&id) {
            continue;
        }
        let position = instruction.get_others(&id, &positions);
        match position {
            Some((a, x, y)) => {
                positions.insert(a.clone(), (x, y));
                if id == "SHOVEL" {
                    break;
                }
            }
            None => queue.push_back((id.clone(), instruction)),
        }
    }
    *positions.get("SHOVEL").unwrap()
}

fn solve2(v: &[(String, Instruction)]) -> (i32, i32) {
    let mut positions = HashMap::new();
    let mut queue = VecDeque::new();
    v.iter().for_each(|p| queue.push_back(p.clone()));
    let mut needed: HashSet<String> = vec!["HSGQ", "SCPTNS"]
        .into_iter()
        .map(|s| s.to_string())
        .collect();

    positions.insert("JD".to_string(), (1,1));

    let mut count = 0;
    while let Some((id, instruction)) = queue.pop_front() {
        count += 1;
        if count > 10000 {
            queue.push_back((id.clone(), instruction));
            println!("{queue:?}");
            break;
        }
        let position = instruction.get_others(&id, &positions);
        match position {
            Some((a, x, y)) => {
                positions.insert(a.clone(), (x, y));
                count = 0;
            }
            None => queue.push_back((id.clone(), instruction)),
        }
    }

    println!("{positions:?}");
    println!("{}", positions.len());
    *positions.get("X").unwrap()
}

fn parse(s: &str) -> Vec<(String, Instruction)> {
    s.lines().map(Instruction::parse).collect()
}

#[derive(Debug, Clone)]
enum Instruction {
    At(i32, i32),
    Between(String, String),
    From(i32, i32, String),
}
impl Instruction {
    fn get_others(
        &self,
        id: &str,
        positions: &HashMap<String, (i32, i32)>,
    ) -> Option<(String, i32, i32)> {
        match self {
            Instruction::At(a, b) => Some((id.to_string(), *a, *b)),
            Instruction::Between(a, b) => {
                if let (Some(a), Some(b)) = (positions.get(a), positions.get(b)) {
                    return Some((id.to_string(), (a.0 + b.0) / 2, (a.1 + b.1) / 2));
                }
                if let (Some(id), Some(a)) = (positions.get(id), positions.get(a)) {
                    return Some((b.to_string(), 2 * id.0 - a.0, 2 * id.1 - a.1));
                }
                if let (Some(id), Some(b)) = (positions.get(id), positions.get(b)) {
                    return Some((a.to_string(), 2 * id.0 - b.0, 2 * id.1 - b.1));
                }
                None
            }
            Instruction::From(x, y, a) => {
                if let Some(a) = positions.get(a) {
                    return Some((id.to_string(), a.0 + x, a.1 + y));
                }
                if let Some(id) = positions.get(id) {
                    return Some((a.to_string(), id.0 - x, id.1 - y));
                }
                None
            }
        }
    }
    fn parse(s: &str) -> (String, Self) {
        if s.contains(" is at ") {
            let v: Vec<_> = s.split(" is at ").collect();
            let nums: Vec<i32> = v[1].split(',').map(|s| s.parse().unwrap()).collect();
            return (v[0].to_string(), Self::At(nums[0], nums[1]));
        }
        if s.contains("between") {
            let v: Vec<_> = s.split(" is between ").collect();
            let nums: Vec<_> = v[1].split(" and ").collect();
            return (
                v[0].to_string(),
                Self::Between(nums[0].to_string(), nums[1].to_string()),
            );
        }
        let v: Vec<_> = s.split(" is ").collect();
        let v2: Vec<_> = v[1].split(" from ").collect();
        let nums: Vec<i32> = v2[0]
            .split(",")
            .map(|s| s.trim_prefix('+').parse().unwrap())
            .collect();
        (
            v[0].to_string(),
            Self::From(nums[0], nums[1], v2[1].to_string()),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::seven::{parse, solve};

    const TEST: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    #[test]
    fn test_solve() {
        assert_eq!(solve(&parse(TEST)), (10185, 13797));
    }
}
