use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    path::Path,
};

pub fn run(p: &Path) {
    let s = fs::read_to_string(p).unwrap();
    let v = parse(&s);
    println!("{}", solve(&v));
    // I have spent way too much time on this. This is good enoguh.
    for _ in 0..100 {
        let p = solve2(&v, &[(47, 30), (29, 59), (56, 35)]);
        if p == (0, 0) {
            continue;
        }
        println!("{},{}", p.0, p.1);
        break;
    }
}

fn build_grid(old_m: &HashMap<u64, HashSet<u64>>) -> HashMap<u64, (usize, usize)> {
    let mut m: HashMap<u64, HashSet<u64>> = HashMap::new();
    for (k, v) in old_m.iter() {
        if let Some(set2) = m.get_mut(k) {
            for &n in v {
                set2.insert(n);
            }
        } else {
            m.insert(*k, v.clone());
        }
        for &n in v {
            if let Some(set2) = m.get_mut(&n) {
                set2.insert(*k);
            } else {
                m.insert(n, vec![*k].into_iter().collect());
            }
        }
    }
    let mut corners = Vec::new();
    for (k, v) in m.iter() {
        if v.len() == 2 {
            corners.push(*k);
        }
    }
    let mut map = HashMap::new();
    let mut reverse_map = HashMap::new();
    map.insert(corners[0], (0, 0));
    reverse_map.insert((0, 0), corners[0]);

    let mut queue_edges = VecDeque::new();
    let mut set = HashSet::new();
    set.insert(corners[0]);

    let mut queue = VecDeque::new();
    for (i, &n) in m.get(&corners[0]).unwrap().iter().enumerate() {
        if i == 0 {
            queue_edges.push_back((n, (1, 0), (1, 0)));
        } else {
            queue_edges.push_back((n, (0, 1), (0, 1)));
        }
        set.insert(n);
    }
    while let Some((n, coords, dir)) = queue_edges.pop_front() {
        map.insert(n, coords);
        reverse_map.insert(coords, n);

        let neighbors = m.get(&n).unwrap();
        for &neighbor in neighbors {
            if set.contains(&neighbor) {
                continue;
            }
            set.insert(neighbor);
            let neighbor_n = m.get(&neighbor).unwrap().len();
            let new_coords = (coords.0 + dir.0, coords.1 + dir.1);
            if neighbor_n == 2 {
                queue_edges.push_back((neighbor, new_coords, (dir.1, dir.0)));
            } else if neighbor_n == 3 {
                queue_edges.push_back((neighbor, new_coords, dir));
            } else {
                queue.push_back(neighbor);
                continue;
            }
        }
    }
    while let Some(n) = queue.pop_front() {
        let mut inserted_neighbors = Vec::new();
        for &neighbor in m.get(&n).unwrap() {
            if map.contains_key(&neighbor) {
                inserted_neighbors.push(neighbor);
            }
            if !set.contains(&neighbor) {
                set.insert(neighbor);
                queue.push_back(neighbor);
            }
        }
        if inserted_neighbors.len() < 2 {
            queue.push_back(n);
            continue;
        }
        let mut added = false;
        'outer: for (i, &n1) in inserted_neighbors.iter().enumerate() {
            for &n2 in inserted_neighbors.iter().skip(i + 1) {
                let &p1 = map.get(&n1).unwrap();
                let &p2 = map.get(&n2).unwrap();
                let (x_min, y_min) = (p1.0.min(p2.0), p1.1.min(p2.1));
                let possible = [
                    (x_min, y_min),
                    (x_min + 1, y_min),
                    (x_min, y_min + 1),
                    (x_min + 1, y_min + 1),
                ];
                let mut empty = Vec::new();
                for p in possible {
                    if !reverse_map.contains_key(&p) {
                        empty.push(p);
                    }
                }
                if empty.len() != 1 {
                    continue;
                }
                map.insert(n, empty[0]);
                reverse_map.insert(empty[0], n);
                added = true;
                break 'outer;
            }
        }
        if !added {
            queue.push_back(n);
        }
    }
    map
}

fn solve(m: &HashMap<u64, HashSet<u64>>) -> u64 {
    let grid = build_grid(m);
    let (mut x_max, mut y_max) = (0, 0);
    for &(x, y) in grid.values() {
        x_max = x_max.max(x);
        y_max = y_max.max(y);
    }
    let mut new_grid = vec![vec![0; y_max + 1]; x_max + 1];
    for (&k, &(x, y)) in grid.iter() {
        new_grid[x][y] = k;
    }
    new_grid[x_max / 2][y_max / 2]
}

fn rotate(p: (i32, i32), r: (i32, i32)) -> (i32, i32) {
    (r.0 - (p.1 - r.1), r.1 + (p.0 - r.0))
}

fn solve2(m: &HashMap<u64, HashSet<u64>>, placed: &[(i32, i32)]) -> (i32, i32) {
    assert_eq!(placed.len(), 3);
    let grid = build_grid(m);

    let (mut x_max, mut y_max) = (0, 0);
    for &(x, y) in grid.values() {
        x_max = x_max.max(x as i32);
        y_max = y_max.max(y as i32);
    }

    let mut points = Vec::new();
    for i in 1..=3 {
        let point = *grid.get(&i).unwrap();
        points.push((point.0 as i32, point.1 as i32));
    }
    if let Some(value) = get_pos(placed, &grid, &points) {
        return value;
    }
    (0, 0)
}

fn get_pos(
    placed: &[(i32, i32)],
    grid: &HashMap<u64, (usize, usize)>,
    points: &[(i32, i32)],
) -> Option<(i32, i32)> {
    for i in 0..4 {
        let new_points: Vec<_> = points
            .iter()
            .cloned()
            .map(|mut p| {
                for _ in 0..i {
                    p = rotate(p, (0, 0));
                }
                p
            })
            .collect();
        let diff = (placed[0].0 - new_points[0].0, placed[0].1 - new_points[0].1);
        let new_points: Vec<_> = new_points
            .into_iter()
            .map(|p| (p.0 + diff.0, p.1 + diff.1))
            .collect();
        if new_points == placed {
            let p = grid.get(&2026).unwrap();
            let mut p = (p.0 as i32, p.1 as i32);
            for _ in 0..i {
                p = rotate(p, (0, 0));
            }
            p = (p.0 + diff.0, p.1 + diff.1);
            return Some(p);
        }
    }
    None
}

fn parse(s: &str) -> HashMap<u64, HashSet<u64>> {
    s.lines()
        .map(|l| {
            let mut iterator = l.split('-');
            let id = iterator.next().unwrap().parse().unwrap();
            let split = iterator.next().unwrap().split(',');
            let v = split.map(|n| n.parse().unwrap()).collect();
            (id, v)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::six::{parse, solve, solve2};

    const TEST1: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    #[test]
    fn test_solve() {
        let parsed = &parse(TEST1);
        assert_eq!(solve(parsed), 6);
    }
    #[test]
    fn test_solve2() {
        let parsed = &parse(TEST1);
        assert_eq!(solve2(parsed, &[(11, 20), (10, 22), (12, 20)]), (12, 22));
    }
}
