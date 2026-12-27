use std::collections::HashMap;

advent_of_code::solution!(9);

fn parse(input: &str) -> HashMap<(i64, i64), Vec<char>> {
    let mut map = HashMap::new();

    for (r, line) in input.lines().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            let shapes = match ch {
                '#' => continue,
                '.' => vec!['F', '|', '-', 'L', '7', 'J'],
                _ => vec![ch],
            };

            map.insert((r as i64, c as i64), shapes);
        }
    }

    map
}

/// dirs returns an array of bool that indicates whether connection is there in the sequence of up,
/// right, down, left.
fn dirs(shape: char) -> [bool; 4] {
    match shape {
        'F' => [false, true, true, false],
        '|' => [true, false, true, false],
        '-' => [false, true, false, true],
        'L' => [true, true, false, false],
        '7' => [false, false, true, true],
        'J' => [true, false, false, true],
        _ => panic!("not supported"),
    }
}

const STEP: [(i64, i64); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

fn fits(map: &HashMap<(i64, i64), Vec<char>>, r: i64, c: i64, shape: char) -> bool {
    for d in 0..4 {
        let neighbor = map.get(&(r + STEP[d].0, c + STEP[d].1));
        if dirs(shape)[d] {
            match neighbor {
                None => return false,
                Some(shapes) => {
                    if !shapes.iter().any(|x| dirs(*x)[(d + 2) % 4]) {
                        return false;
                    }
                }
            };
        } else {
            match neighbor {
                None => continue,
                Some(shapes) => {
                    if !(shapes.iter().any(|x| !dirs(*x)[(d + 2) % 4])) {
                        return false;
                    }
                }
            };
        }
    }

    true
}

/// | takes 2 microseconds to print.
/// - takes 3 microseconds to print.
/// F takes 5 microseconds to print.
/// 7 takes 7 microseconds to print.
/// L takes 11 microseconds to print.
/// J takes 13 microseconds to print.
fn cost(shape: &char) -> u64 {
    match shape {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut map = parse(input);

    loop {
        let mut changed = false;
        let keys: Vec<(i64, i64)> = map.keys().copied().collect();
        for (r, c) in keys {
            let keep: Vec<char> = map[&(r, c)]
                .iter()
                .copied()
                .filter(|&x| fits(&map, r, c, x))
                .collect();
            if keep.len() < map[&(r, c)].len() {
                map.insert((r, c), keep);
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    Some(sum(map))
}

fn sum(map: HashMap<(i64, i64), Vec<char>>) -> u64 {
    let mut sum = 0;
    for ((r, c), v) in map {
        if v.len() == 1 {
            let cost = cost(&v[0]) * (1 + (r * 1) + (c * 1000)) as u64;
            sum += cost;
        }
    }

    sum
}

/// follow parents from x to the root. Two tiles are in the same piece if they have the same root.
fn find(parent: &mut HashMap<(i64, i64), (i64, i64)>, x: (i64, i64)) -> (i64, i64) {
    let p = *parent.get(&x).unwrap_or(&x);
    if p == x {
        // root is found
        return x;
    }

    let root = find(parent, p);
    // OPTIONAL shortcut: point straight at the root
    // parent.insert(x, root);
    root
}

fn closes_loop(r: i64, c: i64, ch: char, parent: &mut HashMap<(i64, i64), (i64, i64)>) -> bool {
    let d: Vec<usize> = (0..4).filter(|&d| dirs(ch)[d]).collect();
    // Because each shape at most will have only two directions!!!
    let n1 = (r + STEP[d[0]].0, c + STEP[d[0]].1);
    let n2 = (r + STEP[d[1]].0, c + STEP[d[1]].1);
    find(parent, n1) == find(parent, n2)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Step 1
    let mut map = parse(input);
    loop {
        loop {
            let mut changed = false;
            let keys: Vec<(i64, i64)> = map.keys().copied().collect();
            for (r, c) in keys {
                let keep: Vec<char> = map[&(r, c)]
                    .iter()
                    .copied()
                    .filter(|&x| fits(&map, r, c, x))
                    .collect();
                if keep.len() < map[&(r, c)].len() {
                    map.insert((r, c), keep);
                    changed = true;
                }
            }

            if !changed {
                break;
            }
        }
        // Step 2
        let mut parent: HashMap<(i64, i64), (i64, i64)> = HashMap::new();
        for (&(r, c), shapes) in &map {
            for d in 0..4 {
                if shapes.iter().all(|&s| dirs(s)[d]) {
                    let a = find(&mut parent, (r, c));
                    let b = find(&mut parent, (r + STEP[d].0, c + STEP[d].1));
                    parent.insert(a, b);
                }
            }
        }

        // step 3
        let mut changed = false;
        let keys: Vec<(i64, i64)> = map.keys().copied().collect();
        for (r, c) in keys {
            let chars = &map[&(r, c)];
            if chars.len() == 1 {
                continue;
            }
            let keep: Vec<char> = map[&(r, c)]
                .iter()
                .copied()
                .filter(|&ch| !closes_loop(r, c, ch, &mut parent))
                .collect();
            if keep.len() < chars.len() {
                map.insert((r, c), keep);
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    Some(sum(map))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(50104));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(662985));
    }
}
