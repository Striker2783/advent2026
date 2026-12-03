use std::{collections::HashMap, fs, path::Path};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let v = parse(&s);
    println!("{}", solve1(&v));
    println!("{}", solve2(&v));
}

fn solve1(v: &[Vec<u8>]) -> u64 {
    let mut coordinates = Vec::new();
    for (i, row) in v.iter().enumerate() {
        for (j, &c1) in row.iter().enumerate() {
            if c1 == b'#' {
                coordinates.push((i, j));
            }
        }
    }
    let mut count = 0;
    for (i, &v1) in coordinates.iter().enumerate() {
        for &v2 in coordinates.iter().skip(i + 1) {
            if v1.0 >= v2.0 || v1.1 >= v2.1 {
                continue;
            }
            if v2.0 - v1.0 != v2.1 - v1.1 {
                continue;
            }
            if v[v1.0][v2.1] != b'#' || v[v2.0][v1.1] != b'#' {
                continue;
            }
            count += 1;
        }
    }
    count
}

fn solve2(v: &[Vec<u8>]) -> u64 {
    let mut coordinates = Vec::new();
    for (i, row) in v.iter().enumerate() {
        for (j, &c1) in row.iter().enumerate() {
            if c1 == b'#' {
                coordinates.push((i as i32, j as i32));
            }
        }
    }
    let mut count = 0;
    for (i, &v1) in coordinates.iter().enumerate() {
        for &v2 in coordinates.iter().skip(i + 1) {
            let diff = (v2.0 - v1.0, v2.1 - v1.1);
            let p3 = (v2.0 + diff.1, v2.1 - diff.0);
            if p3.0 < 0
                || p3.0 >= v.len() as i32
                || p3.1 < 0
                || p3.1 >= v[0].len() as i32
                || v[p3.0 as usize][p3.1 as usize] != b'#'
            {
                continue;
            }
            let p4 = (p3.0 - diff.0, p3.1 - diff.1);
            if p4.0 < 0
                || p4.0 >= v.len() as i32
                || p4.1 < 0
                || p4.1 >= v[0].len() as i32
                || v[p4.0 as usize][p4.1 as usize] != b'#'
            {
                continue;
            }
            let p0 = (p4.0 - diff.1, p4.1 + diff.0);
            if p0.0 != v1.0 || p0.1 != v1.1 {
                continue;
            }
            count += 1;
        }
    }
    count / 2
}

fn parse(s: &str) -> Vec<Vec<u8>> {
    s.lines().map(|l| l.as_bytes().to_vec()).collect()
}

#[cfg(test)]
mod tests {
    use crate::three::{parse, solve1, solve2};

    #[test]
    fn test_solve() {
        assert_eq!(
            solve1(&parse(
                "#.#.#
.....
#.#.#
.....
#.#.#
"
            )),
            5
        );
        assert_eq!(
            solve1(&parse(
                "#####
#####
#####
#####
#####
"
            )),
            30
        );
    }
    #[test]
    fn test_solve2() {
        assert_eq!(
            solve2(&parse(
                "#...#
.....
.....
.....
#...#
"
            )),
            1
        );
        assert_eq!(
            solve2(&parse(
                "#.###
.##.#
##.##
.#.#.
.##.#
"
            )),
            5
        );
        assert_eq!(
            solve2(&parse(
                "#######
#######
#######
#######
#######
#######
#######
"
            )),
            196
        );
    }
}
