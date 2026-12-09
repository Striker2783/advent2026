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
    get_time(v)
}

fn is_valid2(v: &Vec<Vec<u8>>) -> bool {
    let barriers = v.iter().flatten().filter(|b| **b == b'#').count();
    let (n, m) = (v.len(), v[0].len());
    let mut set = vec![vec![false; m]; n];
    for i in 0..n {
        'iter: for j in 0..m {
            let mut slow = (i, j, 0);
            let mut fast = (i, j, 0);
            let mut count = 0;
            loop {
                slow.2 = step(v, &mut slow.0, &mut slow.1, slow.2);
                count += 1;
                if v[slow.0][slow.1] == b'.' || v[slow.0][slow.1] == b'#' {
                    continue 'iter;
                }
                fast.2 = step(v, &mut fast.0, &mut fast.1, fast.2);
                if v[fast.0][fast.1] == b'.' || v[fast.0][fast.1] == b'#' {
                    continue 'iter;
                }
                fast.2 = step(v, &mut fast.0, &mut fast.1, fast.2);
                if v[fast.0][fast.1] == b'.' || v[fast.0][fast.1] == b'#' {
                    continue 'iter;
                }
                if (slow.0 == fast.0) && (slow.1 == fast.1) {
                    break;
                }
            }
            if count < (n * m) - barriers {
                if count > 100 {
                    println!("{count} {}", (n * m) - barriers - 1);
                }
                return false;
            }
        }
    }
    true
}

fn is_valid(v: &Vec<Vec<u8>>) -> bool {
    let (n, m) = (v.len(), v[0].len());
    let barriers = v.iter().flatten().filter(|b| **b == b'#').count();
    let mut set = vec![vec![false; m]; n];
    for i in 0..n {
        'iter: for j in 0..m {
            if v[i][j] == b'.' || v[i][j] == b'#' {
                continue;
            }
            let (mut i2, mut j2) = (i, j);
            let mut dir = 0;
            let mut count = 0;
            loop {
                count += 1;
                if v[i2][j2] == b'.' || v[i2][j2] == b'#' || set[i2][j2] {
                    continue 'iter;
                }
                set[i2][j2] = true;
                let new_dir = step(v, &mut i2, &mut j2, dir);
                dir = new_dir;
                if i2 == i && j2 == j {
                    break;
                }
            }
            if count < (n * m) - barriers {
                if count > 100 {
                    println!("{count} {}", (n * m) - barriers - 1);
                }
                return false;
            }
        }
    }
    true
}

fn step(v: &Vec<Vec<u8>>, i2: &mut usize, j2: &mut usize, dir: usize) -> usize {
    let new_dir = get_next(v[*i2][*j2], dir);
    (*i2, *j2) = match new_dir {
        0 => (*i2 - 1, *j2),
        1 => (*i2, *j2 + 1),
        2 => (*i2 + 1, *j2),
        3 => (*i2, *j2 - 1),
        _ => unreachable!(),
    };
    new_dir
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
    if !found {
        return Some(v);
    }
    let chars_cw = get_chars(&v, i, j);
    for &(b, (connect1, connect2), _) in CHARACTERS {
        if blocked(chars_cw[connect1], connect1) || blocked(chars_cw[connect2], connect2) {
            continue;
        }
        let mut v_clone = v.clone();
        v_clone[i][j] = b;
        deduce(&mut v_clone);
        if !is_valid2(&v_clone) {
            continue;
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
    use crate::nine::{parse, solve, solve2};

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
}
