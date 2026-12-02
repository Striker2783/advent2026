use std::{collections::HashMap, fs, path::Path};

const ARRAY: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    println!("{}", solve1(&s));
    println!("{}", solve2(&s));
}

fn solve1(program: &str) -> u64 {
    let mut map = HashMap::new();
    for (i, &c) in ARRAY.iter().enumerate() {
        map.insert(c, i);
    }
    let mut distance = 0;
    for c in program.chars() {
        if c == ARRAY[distance % 6] {
            distance += 6;
            continue;
        }
        let mut c_i = *map.get(&c).unwrap();
        let curr_i = distance % 6;
        if curr_i > c_i {
            c_i += 6;
        }
        distance += c_i - curr_i;
    }
    distance as u64
}

fn solve2(program: &str) -> u64 {
    let mut map = HashMap::new();
    for (mut i, &c) in ARRAY.iter().enumerate() {
        if i == 0 {
            i = 6;
        }
        map.insert(c, i);
    }
    let mut sorted_program: Vec<char> = program.chars().collect();
    sorted_program.sort_by(|&a, &b| map.get(&b).cmp(&map.get(&a)));
    let sorted_program: String = sorted_program.into_iter().collect();
    solve1(&sorted_program)
}

#[cfg(test)]
mod tests {
    use crate::two::{solve1, solve2};

    #[test]
    fn test_solve1() {
        assert_eq!(solve1("roygbv"), 11);
        assert_eq!(solve1("vbgyor"), 30);
        assert_eq!(solve1("vvvvvv"), 35);
    }
    #[test]
    fn test_solve2() {
        assert_eq!(solve2("vrvbvg"), 33);
        assert_eq!(solve2("groovyyoyo"), 55);
        assert_eq!(solve2("roygbvroygbvroygbv"), 103);
    }
}
