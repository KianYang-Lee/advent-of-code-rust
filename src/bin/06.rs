use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(6);

fn parse(input: &str) -> HashMap<u64, Vec<u64>> {
    let mut adj: HashMap<u64, Vec<u64>> = HashMap::new();
    for line in input.lines() {
        let (k, v) = line.split_once('-').unwrap();

        let id: u64 = k.parse().unwrap();
        let chars: Vec<u64> = v.split(',').map(|u| u.parse::<u64>().unwrap()).collect();
        adj.entry(id).or_default().extend(&chars);

        for ch in chars {
            adj.entry(ch).or_default().push(id);
        }
    }

    adj
}

pub fn part_one(input: &str) -> Option<u64> {
    let adj = parse(input);
    let mut alive: HashSet<u64> = adj.keys().copied().collect();

    while alive.len() > 1 {
        let mut ring: HashSet<u64> = HashSet::new();

        for (k, v) in &adj {
            if alive.contains(k) && v.iter().filter(|x| alive.contains(x)).count() < 4 {
                ring.insert(*k);
            }
        }

        for v in ring {
            alive.remove(&v);
        }
    }

    alive.into_iter().next()
}

fn bfs(adj: &HashMap<u64, Vec<u64>>, start: u64) -> HashMap<u64, i64> {
    let mut dist: HashMap<u64, i64> = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(light) = queue.pop_front() {
        let d = dist[&light];
        for &next in &adj[&light] {
            if dist.contains_key(&next) {
                continue;
            }
            dist.insert(next, d + 1);
            queue.push_back(next);
        }
    }

    dist
}

fn layout(adj: &HashMap<u64, Vec<u64>>) -> HashMap<u64, (i64, i64)> {
    let n = adj.len().isqrt() as i64;
    let a = adj.iter().find(|(_, v)| v.len() == 2).unwrap().0;
    let da = bfs(adj, *a);
    let b = adj
        .iter()
        .find(|(k, v)| v.len() == 2 && da[k] == n - 1)
        .unwrap()
        .0;
    let db = bfs(adj, *b);

    let pos: HashMap<u64, (i64, i64)> = adj
        .keys()
        .map(|&k| {
            let row = (da[&k] + db[&k] - (n - 1)) / 2;
            let col = (da[&k] - db[&k] + (n - 1)) / 2;
            (k, (row, col))
        })
        .collect();

    pos
}

/// The 8 turns are 4 rotations, plus the same 4 after a mirror flip. Each is a small rearrangement
/// of (a, b)
fn turn((a, b): (i64, i64), k: usize) -> (i64, i64) {
    match k {
        0 => (a, b),
        1 => (b, -a),  // 90 degree
        2 => (-a, -b), // 180 degree
        3 => (-b, a),  // 270 degree
        4 => (a, -b),  // mirror, then the same 4 turns
        5 => (-b, -a),
        6 => (-a, b),
        7 => (b, a),
        _ => {
            panic!("not supported")
        }
    }
}

fn locate(input: &str, targets: [(i64, i64); 3], want: u64) -> String {
    let adj = parse(input);
    let pos = layout(&adj);

    for k in 0..8 {
        // slide: where light 1 must go, minus where turning puts it
        let p1 = turn(pos[&1], k);
        let slide = (targets[0].0 - p1.0, targets[0].1 - p1.1);
        // place a light: turn it, then slide it
        let place = |id: u64| {
            let p = turn(pos[&id], k);
            (p.0 + slide.0, p.1 + slide.1)
        };

        if place(2) == targets[1] && place(3) == targets[2] {
            let (x, y) = place(want);
            return format!("{x},{y}");
        }
    }

    panic!("no orientation fits");
}

pub fn part_two(input: &str) -> Option<String> {
    Some(locate(input, [(47, 30), (29, 59), (56, 35)], 2026))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file("examples", DAY);
        assert_eq!(locate(&input, [(11, 20), (10, 22), (12, 20)], 7), "12,22");
    }
}
