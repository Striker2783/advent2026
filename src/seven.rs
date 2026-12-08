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
    let mut set = HashSet::new();
    for (id, instruction) in v {
        let mut to_be_added = vec![id];
        match instruction {
            Instruction::At(_, _) => (),
            Instruction::Between(a, b) => {
                to_be_added.push(a);
                to_be_added.push(b);
            }
            Instruction::From(_, _, a) => to_be_added.push(a),
        }
        for a in to_be_added {
            set.insert(a.to_string());
        }
    }
    let map: HashMap<_, _> = set.into_iter().enumerate().map(|(a, b)| (b, a)).collect();

    let (mut lhs, mut rhs) = (Vec::new(), Vec::new());
    for (id, instruction) in v {
        let (l, r) = instruction.get_row(id, &map);
        lhs.push(l);
        rhs.push(r);
    }

    let (lhs, rhs) = rref(&lhs, &rhs).unwrap();

    let &x_id = map.get("X").unwrap();
    for i in 0..lhs.len() {
        if lhs[i][x_id] > 0.0 {
            return (rhs[i].0 as i32, rhs[i].1 as i32);
        }
    }

    unreachable!()
}

// I'm not going to try to write a reduced-row echelon form algorithm because I've done it before and I don't have the time.
// Credit: Gemini
fn rref(lhs: &[Vec<f64>], rhs: &[(f64, f64)]) -> Option<(Vec<Vec<f64>>, Vec<(f64, f64)>)> {
    let rows = lhs.len();
    if rows == 0 || rhs.len() != rows {
        return None;
    }
    let cols = lhs[0].len();
    let rhs_cols = 2; // (f64, f64) has 2 columns

    // 1. Build the augmented matrix [LHS | RHS]
    let mut aug: Vec<Vec<f64>> = Vec::with_capacity(rows);
    for i in 0..rows {
        if lhs[i].len() != cols {
            return None; // Invalid matrix dimensions
        }
        let mut row = Vec::with_capacity(cols + rhs_cols);
        row.extend(&lhs[i]);
        row.push(rhs[i].0);
        row.push(rhs[i].1);
        aug.push(row);
    }

    let total_cols = cols + rhs_cols;
    let mut lead = 0;

    // 2. Gauss-Jordan Elimination
    for r in 0..rows {
        if total_cols <= lead {
            break;
        }

        // Partial pivoting: find the row with the maximum absolute value in the current column
        let mut i = r;
        while aug[i][lead].abs() < 1e-12 {
            i += 1;
            if rows == i {
                i = r;
                lead += 1;
                if total_cols == lead {
                    // Clean up and separate back before returning
                    return Some(extract_result(&aug, cols, rows));
                }
            }
        }

        // Swap rows r and i
        aug.swap(r, i);

        // Normalize the pivot row
        let val = aug[r][lead];
        if val.abs() > 1e-12 {
            for c in 0..total_cols {
                aug[r][c] /= val;
            }
        }

        // Eliminate other rows in this column
        for i in 0..rows {
            if i != r {
                let factor = aug[i][lead];
                for c in 0..total_cols {
                    let sub = aug[r][c] * factor;
                    aug[i][c] -= sub;
                    // Clean up near-zero floating point noise
                    if aug[i][c].abs() < 1e-12 {
                        aug[i][c] = 0.0;
                    }
                }
            }
        }
        lead += 1;
    }

    Some(extract_result(&aug, cols, rows))
}

fn extract_result(aug: &[Vec<f64>], cols: usize, rows: usize) -> (Vec<Vec<f64>>, Vec<(f64, f64)>) {
    let mut new_lhs = vec![vec![0.0; cols]; rows];
    let mut new_rhs = vec![(0.0, 0.0); rows];

    for i in 0..rows {
        for j in 0..cols {
            let val = aug[i][j];
            new_lhs[i][j] = if val.abs() < 1e-12 { 0.0 } else { val };
        }
        let r0 = aug[i][cols];
        let r1 = aug[i][cols + 1];
        new_rhs[i] = (
            if r0.abs() < 1e-12 { 0.0 } else { r0 },
            if r1.abs() < 1e-12 { 0.0 } else { r1 },
        );
    }

    (new_lhs, new_rhs)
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
    fn get_row(&self, id: &str, map: &HashMap<String, usize>) -> (Vec<f64>, (f64, f64)) {
        let mut v = vec![0.0; map.len()];
        v[*map.get(id).unwrap()] = 1.0;
        let rhs = match self {
            Instruction::At(x, y) => (*x as f64, *y as f64),
            Instruction::Between(a, b) => {
                let (a, b) = (*map.get(a).unwrap(), *map.get(b).unwrap());
                v[a] = -0.5;
                v[b] = -0.5;
                (0.0, 0.0)
            }
            Instruction::From(x, y, a) => {
                let a = *map.get(a).unwrap();
                v[a] = -1.0;
                (*x as f64, *y as f64)
            }
        };
        (v, rhs)
    }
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
