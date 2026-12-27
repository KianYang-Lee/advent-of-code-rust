use std::collections::{HashMap, HashSet};

advent_of_code::solution!(3);

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|lines| lines.chars().collect()).collect()
}

fn brute_force(grid: &Vec<Vec<char>>) -> Option<u64>{
    let height = grid.len();
    let width = grid[0].len();
    let mut count = 0;

    // col + s <= width - 1
    for (row, line) in grid.iter().enumerate() {
        for (col, c) in line.iter().enumerate() {
            let max_s = (width - 1 - col).min(height - 1 - row);
            if *c != '#' {
                continue;
            }

            for i in 1..=max_s {
                if grid[row][col + i] == '#' && grid[row + i][col] == '#' && grid[row + i][col + i] == '#' {
                    count += 1;
                }
            }
        }
    }

    Some(count)
}

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse(input);
    brute_force(&parsed)
}

pub fn part_two(input: &str) -> Option<u64> {
    let parsed = parse(input);
    let mut count = 0;

    let mut trees: HashSet<(i64, i64)>= HashSet::new();
    for (r, line) in parsed.iter().enumerate() {
        for (c, ch) in line.iter().enumerate() {
            if *ch == '#' {
                trees.insert((r as i64,c as i64));
            }
        }
    }

    for (r,c) in &trees {
        let (h, w) = (parsed.len(), parsed[0].len());
        for dr in 0..h {
            for dc in 1..w {
                let dr = dr as i64;
                let dc = dc as i64;
                let point_b = (r + dr, c + dc);
                let point_c = (r + dr + dc, c + dc - dr);
                let point_d = (r + dc, c - dr);
                if trees.contains(&point_b) && trees.contains(&point_c) && trees.contains(&point_d) {
                    count += 1;
                }
            }
        }

    }

    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(1));

        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 3));
        assert_eq!(result, Some(196));
    }
}
