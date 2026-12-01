use std::{
    cmp::Reverse, collections::{BinaryHeap, HashMap}, fs, path::Path,
};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let v = parse(&s);
    println!("{}", solve(&v));
    println!("{}", solve2(&v));
}

fn solve(s: &[u64]) -> u64 {
    let mut map = HashMap::new();
    for &n in s {
        map.entry(n).and_modify(|v| *v += 1).or_insert(1);
    }
    let mut heap = BinaryHeap::new();
    for (k, c) in map {
        heap.push((c, k));
    }
    heap.pop().unwrap().1 * heap.pop().unwrap().1 * heap.pop().unwrap().1
}

fn solve2(s: &[u64]) -> u64 {
        let mut map = HashMap::new();
    for &n in s {
        map.entry(n).and_modify(|v| *v += 1).or_insert(1);
    }
    let mut heap = BinaryHeap::new();
    for (k, c) in map {
        heap.push(Reverse((c, k)));
    }
    let mut product = 1;
    for _ in 0..3 {
        product *= heap.pop().unwrap().0.1
    }
    product
}

fn parse(s: &str) -> Vec<u64> {
    s.lines().map(|l| l.parse::<u64>().unwrap()).collect()
}

#[cfg(test)]
mod tests {
    use crate::one::{parse, solve, solve2};

    const TEST1: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    #[test]
    fn test_solve() {
        let s = parse(TEST1);
        assert_eq!(solve(&s), 186276);
        assert_eq!(solve2(&s), 193050);
    }
}
