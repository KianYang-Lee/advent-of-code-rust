use std::collections::{HashMap, VecDeque};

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

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        assert_eq!(result, None);
    }
}
