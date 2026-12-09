use std::{fs, path::Path};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let v = parse(&s);
    println!("{}", solve(&v));
}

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

fn blocks(c: u8, direction: usize) -> bool {
    !connects(c, direction) && c != b'.'
}

fn solve(v: &[Vec<u8>]) -> u64 {
    let mut v = v.to_vec();
    deduce(&mut v);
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
                let simplifier = |connect: (usize, usize), blocked: (usize, usize)| {
                    (connects(char_cw[connect.0], connect.0)
                        && connects(char_cw[connect.1], connect.1))
                        || (blocks(char_cw[blocked.0], blocked.0)
                            && blocks(char_cw[blocked.1], blocked.1))
                };
                if simplifier((0, 2), (1, 3)) {
                    v[i][j] = b'|';
                } else if simplifier((1, 3), (0, 2)) {
                    v[i][j] = b'-';
                } else if simplifier((1, 2), (0, 3)) {
                    v[i][j] = b'F';
                } else if simplifier((2, 3), (0, 1)) {
                    v[i][j] = b'7';
                } else if simplifier((0, 1), (2, 3)) {
                    v[i][j] = b'L';
                } else if simplifier((0, 3), (1, 2)) {
                    v[i][j] = b'J';
                } else {
                    return;
                }
                changes += 1;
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
    use crate::nine::{parse, solve};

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
}
