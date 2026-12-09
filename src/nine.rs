use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let v = parse(&s);
    println!("{}", solve(&v));
    println!("{}", solve2(&v));
}

const CHARACTERS: &[(u8, (usize, usize), (usize, usize))] = &[
    (b'|', (0, 2), (1, 3)),
    (b'-', (1, 3), (0, 2)),
    (b'F', (1, 2), (0, 3)),
    (b'7', (2, 3), (0, 1)),
    (b'L', (0, 1), (2, 3)),
    (b'J', (0, 3), (1, 2)),
];
fn get_chars(v: &[Vec<u8>], i: usize, j: usize) -> [u8; 4] {
    let mut result = [0; 4];
    // Above
    result[0] = if i == 0 { b'#' } else { v[i - 1][j] };
    // Right
    result[1] = if j == v[0].len() - 1 {
        b'#'
    } else {
        v[i][j + 1]
    };
    // Below
    result[2] = if i == v.len() - 1 { b'#' } else { v[i + 1][j] };
    // Left
    result[3] = if j == 0 { b'#' } else { v[i][j - 1] };
    result
}

fn connects(c: u8, direction: usize) -> bool {
    match direction {
        0 => c == b'|' || c == b'F' || c == b'7',
        1 => c == b'-' || c == b'7' || c == b'J',
        2 => c == b'|' || c == b'L' || c == b'J',
        3 => c == b'-' || c == b'L' || c == b'F',
        _ => unreachable!(),
    }
}

fn blocked(c: u8, direction: usize) -> bool {
    !connects(c, direction) && c != b'.'
}

fn solve(v: &[Vec<u8>]) -> u64 {
    let mut v = v.to_vec();
    deduce(&mut v);
    print_v(&v);
    get_time(v)
}

fn get_loop_length(v: &Vec<Vec<u8>>, i: usize, j: usize) -> Option<usize> {
    let mut count = 0;
    let mut visited = vec![vec![false; v[0].len()]; v.len()];
    let (mut i2, mut j2, mut dir) = (i, j, 0);
    loop {
        if visited[i2][j2] {
            return None;
        }
        visited[i2][j2] = true;
        count += 1;
        dir = get_next(v[i2][j2], dir);
        (i2, j2) = match dir {
            0 => (i2 - 1, j2),
            1 => (i2, j2 + 1),
            2 => (i2 + 1, j2),
            3 => (i2, j2 - 1),
            _ => unreachable!(),
        };
        if v[i2][j2] == b'.' || v[i2][j2] == b'#' {
            return None;
        }
        if i == i2 && j == j2 {
            break;
        }
        if count == 100000 {
            println!("HEY");
        }
    }
    Some(count)
}

fn get_next(c: u8, dir: usize) -> usize {
    match c {
        b'|' => {
            if dir == 0 {
                0
            } else {
                2
            }
        }
        b'-' => {
            if dir == 1 {
                1
            } else {
                3
            }
        }
        b'F' => {
            if dir == 0 {
                1
            } else {
                2
            }
        }
        b'7' => {
            if dir == 1 {
                2
            } else {
                3
            }
        }
        b'L' => {
            if dir == 2 {
                1
            } else {
                0
            }
        }
        b'J' => {
            if dir == 2 {
                3
            } else {
                0
            }
        }
        _ => unreachable!(),
    }
}

fn deduce2(v: Vec<Vec<u8>>) -> Option<Vec<Vec<u8>>> {
    let (n, m) = (v.len(), v[0].len());
    let (mut i, mut j) = (0, 0);
    let mut found = false;
    (0..n).for_each(|i2| {
        (0..m).for_each(|j2| {
            if v[i2][j2] != b'.' {
                return;
            }
            i = i2;
            j = j2;
            found = true;
        });
    });
    let barriers = v.iter().flatten().filter(|b| **b == b'#').count();
    if !found {
        let length = get_loop_length(&v, 0, 0)?;
        if length == n * m - barriers {
            return Some(v);
        } else {
            return None;
        }
    }
    let chars_cw = get_chars(&v, i, j);
    for &(b, (connect1, connect2), _) in CHARACTERS {
        if blocked(chars_cw[connect1], connect1) || blocked(chars_cw[connect2], connect2) {
            continue;
        }
        let mut v_clone = v.clone();
        v_clone[i][j] = b;
        deduce(&mut v_clone);
        if let Some(length) = get_loop_length(&v_clone, i, j) {
            if length == n * m - barriers {
                return Some(v_clone);
            } else {
                if length > 100 {
                    println!("{length}");
                }
                continue;
            }
        }
        if let Some(v) = deduce2(v_clone) {
            return Some(v);
        }
    }
    None
}

fn print_v(v: &Vec<Vec<u8>>) {
    for v in v {
        println!("{}", v.iter().cloned().map(char::from).collect::<String>())
    }
}

fn solve2(v: &Vec<Vec<u8>>) -> u64 {
    let mut v = v.to_vec();
    deduce(&mut v);
    let v = deduce2(v).unwrap();
    print_v(&v);
    get_time(v)
}

fn get_time(v: Vec<Vec<u8>>) -> u64 {
    let (n, m) = (v.len(), v[0].len());
    let mut sum = 0;
    (0..n).for_each(|i| {
        (0..m).for_each(|j| {
            if v[i][j] == b'.' || v[i][j] == b'#' {
                return;
            }
            let base = get_base_value(v[i][j]);
            let position = get_position(i, j);
            sum += base * position;
        });
    });
    sum
}

fn deduce(v: &mut Vec<Vec<u8>>) {
    let (n, m) = (v.len(), v[0].len());
    loop {
        let mut changes = 0;
        (0..n).for_each(|i| {
            (0..m).for_each(|j| {
                if v[i][j] != b'.' {
                    return;
                }
                let char_cw = get_chars(&*v, i, j);
                for &(b, connect, (blocked1, blocked2)) in CHARACTERS {
                    if (connects(char_cw[connect.0], connect.0)
                        && connects(char_cw[connect.1], connect.1))
                        || (blocked(char_cw[blocked1], blocked1)
                            && blocked(char_cw[blocked2], blocked2))
                    {
                        v[i][j] = b;
                        changes += 1;
                        return;
                    }
                }
            });
        });
        if changes == 0 {
            break;
        }
    }
}

fn get_position(i: usize, j: usize) -> u64 {
    1 + (i as u64) + (j as u64) * 1000
}

fn get_base_value(c: u8) -> u64 {
    match c {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => unreachable!(),
    }
}

fn parse(s: &str) -> Vec<Vec<u8>> {
    s.lines().map(|l| l.as_bytes().to_vec()).collect()
}

#[cfg(test)]
mod tests {
    use crate::nine::{get_loop_length, parse, solve, solve2};

    const TEST: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
    #[test]
    fn test_solve() {
        let v = parse(TEST);
        assert_eq!(solve(&v), 1853455);
    }
    #[test]
    fn test_solve2() {
        let v = parse(TEST);
        assert_eq!(solve2(&v), 2663193);
    }
    #[test]
    fn test_get_loop_length() {
        let s = "F-----7\nL-----J";
        let v = parse(s);
        assert_eq!(get_loop_length(&v, 0, 0), Some(14));
        assert_eq!(get_loop_length(&parse("F--.\nL--."), 0, 0), None);
    }
}
