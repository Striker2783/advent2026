use std::{collections::HashSet, fs, path::Path};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let v = parse(&s);
    println!("{}", solve(&v));
    println!("{}", solve2(&v));
}

type CharMap = (u8, (usize, usize), (usize, usize));

const CHARACTERS: &[CharMap] = &[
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

fn get_end(v: &[Vec<u8>], i: usize, j: usize, dir: usize) -> Option<(usize, usize, usize)> {
    let mut visited = vec![vec![false; v[0].len()]; v.len()];
    let (mut i2, mut j2, mut dir) = (i, j, dir);
    let mut count = 0;
    loop {
        if visited[i2][j2] {
            return None;
        }
        count += 1;
        visited[i2][j2] = true;
        dir = get_next(v[i2][j2], dir);
        (i2, j2) = match dir {
            0 => (i2 - 1, j2),
            1 => (i2, j2 + 1),
            2 => (i2 + 1, j2),
            3 => (i2, j2 - 1),
            _ => unreachable!(),
        };
        if v[i2][j2] == b'#' {
            return None;
        }
        if (i == i2 && j == j2) || v[i2][j2] == b'.' {
            break;
        }
    }
    Some((count, i2, j2))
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

fn deduce2(mut v: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let (n, m) = (v.len(), v[0].len());
    let barriers = v.iter().flatten().cloned().filter(|&b| b == b'#').count();
    loop {
        let mut changed = false;
        (0..n).for_each(|i| {
            (0..m).for_each(|j| {
                if v[i][j] != b'.' {
                    return;
                }
                let neighbors = get_chars(&v, i, j);
                let mut blocked_set = HashSet::new();
                (0..4).for_each(|dir| {
                    if (dir == 0 && i == 0)
                        || (dir == 1 && j == m - 1)
                        || (dir == 2 && i == n - 1)
                        || (dir == 3 && j == 0)
                    {
                        blocked_set.insert(dir);
                        return;
                    }
                    let (i2, j2) = apply_dir(i, j, dir);
                    if connects(neighbors[dir], dir)
                        && let Some((l, x, y)) = get_end(&v, i2, j2, dir)
                    {
                        if x.abs_diff(i) + y.abs_diff(j) != 1 {
                            return;
                        }
                        if l == n * m - barriers - 2 {
                            return;
                        }
                        blocked_set.insert(get_directiom(i, j, x, y));
                        return;
                    }
                    if blocked(neighbors[dir], dir) {
                        blocked_set.insert(dir);
                    }
                });
                if blocked_set.len() == 2 {
                    for &(b, _, (blocked1, blocked2)) in CHARACTERS {
                        if !blocked_set.contains(&blocked1) || !blocked_set.contains(&blocked2) {
                            continue;
                        }
                        v[i][j] = b;
                    }
                    changed = true;
                }
                deduce(&mut v);
            });
        });
        if !changed {
            break;
        }
    }
    v
}

fn get_directiom(i: usize, j: usize, x: usize, y: usize) -> usize {
    if x + 1 == i {
        0
    } else if y == j + 1 {
        1
    } else if x == i + 1 {
        2
    } else {
        3
    }
}

fn apply_dir(i: usize, j: usize, dir: usize) -> (usize, usize) {
    match dir {
        0 => (i - 1, j),
        1 => (i, j + 1),
        2 => (i + 1, j),
        3 => (i, j - 1),
        _ => unreachable!(),
    }
}

fn solve2(v: &[Vec<u8>]) -> u64 {
    let mut v = v.to_vec();
    deduce(&mut v);
    let v = deduce2(v);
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
    use crate::nine::{get_end, parse, solve, solve2};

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
        let s = ".-----7\nL-----J";
        let v = parse(s);
        assert_eq!(get_end(&v, 0, 1, 1), Some((13, 0, 0)));
    }
}
