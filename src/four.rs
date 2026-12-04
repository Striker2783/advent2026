use std::{fs, path::Path};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let v = parse(&s);
    println!("{}", solve1(&v));
    println!("{}", solve2(&v));
}

fn solve1(v: &[String]) -> u64 {
    let mut count = 0;
    for s in v {
        count += printer_len(s);
    }
    count
}
fn solve2(v: &[String]) -> u64 {
    printer_len(&v.iter().map(|s| s.to_owned()).collect())
}

fn printer_len(s: &String) -> u64 {
    let n = s.len();
    'length: for l in 1..=n {
        let mut chars = vec![b'?'; l];
        for i in 0..n {
            let chars_i = i % l;
            let curr = s.as_bytes()[i];
            if chars[chars_i] != b'?' && curr != b'?' {
                if chars[chars_i] != curr {
                    continue 'length;
                } else {
                    continue;
                }
            }
            if chars[chars_i] == b'?' {
                chars[chars_i] = curr;
            }
        }
        return l as u64;
    }
    unreachable!()
}

fn parse(s: &str) -> Vec<String> {
    s.lines().map(|l| l.to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use crate::four::{parse, solve1, solve2};

    const TEST: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    #[test]
    fn test_solve1() {
        assert_eq!(solve1(&parse(TEST)), 16);
    }
    const TEST2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    #[test]
    fn test_solve2() {
        assert_eq!(solve2(&parse(TEST2)), 16);
    }
}
