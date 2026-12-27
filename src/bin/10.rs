use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

advent_of_code::solution!(10);

fn parse_grid(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|x| x.chars().collect()).collect()
}

fn parse(input: &str) -> Vec<Vec<Vec<char>>> {
    input.split("\n\n").map(|x| parse_grid(x)).collect()
}

fn bfs(grid: &[Vec<char>], start: (usize, usize)) -> u64 {
    // dist is a lookup table that records, for each tile BFS has reached, how many steps that tile is from the
    // robot.
    let mut dist: HashMap<(usize, usize), u64> = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert(start, 0);
    queue.push_back(start);

    while let Some((r, c)) = queue.pop_front() {
        // base case
        if grid[r][c] == 'S' {
            return dist[&(r, c)];
        }
        let d = dist[&(r, c)];
        // DIRS is direction following UP, RIGHT, DOWN, LEFT.
        for (nr, nc) in [(r - 1, c), (r, c + 1), (r + 1, c), (r, c - 1)] {
            // 1. if it is a wall, skip it
            if grid[nr][nc] == '#' {
                continue;
            }

            // 2. if it is already in dist, skip it
            if dist.contains_key(&(nr, nc)) {
                continue;
            }

            // 3. record its distance, d + 1
            dist.insert((nr, nc), d + 1);

            // 4. add it to the back of the queue
            queue.push_back((nr, nc));
        }
    }

    panic!("robot can't reach a shelter");
}

pub fn part_one(input: &str) -> Option<u64> {
    let regions = parse(input);

    // safe value of mut identity
    let mut answer = 1;
    for region in regions {
        // safe value of add identity
        let mut total = 0;
        for (r, row) in region.iter().enumerate() {
            for (c, &ch) in row.iter().enumerate() {
                if ch == '@' {
                    total += bfs(&region, (r, c));
                }
            }
        }

        answer *= total;
    }

    Some(answer)
}

fn shelter_dist(grid: &[Vec<char>]) -> HashMap<(usize, usize), u64> {
    let mut start: Vec<(usize, usize)> = vec![];

    for (r, line) in grid.iter().enumerate() {
        for (c, &ch) in line.iter().enumerate() {
            if ch == 'S' {
                start.push((r, c));
            }
        }
    }

    // multi-source bfs
    let mut dist: HashMap<(usize, usize), u64> = HashMap::new();
    let mut queue = VecDeque::new();

    for s in start {
        dist.insert(s, 0);
        queue.push_back(s);
    }

    while let Some((r, c)) = queue.pop_front() {
        let d = dist[&(r, c)];
        // DIRS is direction following UP, RIGHT, DOWN, LEFT.
        for (nr, nc) in [(r - 1, c), (r, c + 1), (r + 1, c), (r, c - 1)] {
            // 1. if it is a wall, skip it
            if grid[nr][nc] == '#' {
                continue;
            }

            // 2. if it is already in dist, skip it
            if dist.contains_key(&(nr, nc)) {
                continue;
            }

            // 3. record its distance, d + 1
            dist.insert((nr, nc), d + 1);

            // 4. add it to the back of the queue
            queue.push_back((nr, nc));
        }
    }

    dist
}

/// It applies one instruction to every robot at once. A robot facing a wall stays where it is, and
/// the others still move.
fn step(
    grid: &[Vec<char>],
    robots: &[(usize, usize)],
    (dr, dc): (i64, i64),
) -> Vec<(usize, usize)> {
    let mut moved: Vec<(usize, usize)> = Vec::new();
    for &(r, c) in robots {
        let mut nr = (r as i64 + dr) as usize;
        let mut nc = (c as i64 + dc) as usize;
        if grid[nr][nc] == '#' {
            nr = r;
            nc = c;
        }
        moved.push((nr, nc));
    }

    moved
}

fn search(grid: &[Vec<char>], robots: &[(usize, usize)]) -> u64 {
    let table = shelter_dist(grid);
    let max_estimate = robots.iter().map(|p| table[p]).max().unwrap();
    let mut state: Vec<(usize, usize)> = vec![];
    for (r, line) in grid.iter().enumerate() {
        for (c, &ch) in line.iter().enumerate() {
            if ch == '@' {
                state.push((r, c));
            }
        }
    }

    // (so_far + estimate, so_far, the robot state)
    let mut heap: BinaryHeap<(Reverse<u64>, u64, Vec<(usize, usize)>)> = BinaryHeap::new();
    heap.push((Reverse(0), 0, state.clone()));
    let mut best: HashMap<Vec<(usize, usize)>, u64> = HashMap::new();
    best.insert(state, 0);

    while let Some((_, so_far, robots)) = heap.pop() {
        // stale check
        if so_far > best[&robots] {
            continue;
        }
        // base case: goal check
        if robots.iter().all(|&(r, c)| grid[r][c] == 'S') {
            return so_far;
        }

        // neighbors go here
        for d in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
            let next = step(grid, &robots, d);
            let cost = so_far + 1;
            if cost < *best.get(&next).unwrap_or(&u64::MAX) {
                best.insert(next.clone(), cost);
                let est = next.iter().map(|p| table[p]).max().unwrap();
                heap.push((Reverse(cost + est), cost, next));
            }
        }
    }
    panic!("no way home");
}

pub fn part_two(input: &str) -> Option<u64> {
    let regions = parse(input);

    // safe value of mut identity
    let mut answer = 1;
    for region in regions {
        // safe value of add identity
        let mut robots: Vec<(usize, usize)> = Vec::new();
        let mut total = 0;
        for (r, row) in region.iter().enumerate() {
            for (c, &ch) in row.iter().enumerate() {
                if ch == '@' {
                    robots.push((r, c));
                }
            }
        }

        total += search(&region, &robots);
        answer *= total;
    }

    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
