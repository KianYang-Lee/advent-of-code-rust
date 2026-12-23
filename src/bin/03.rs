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
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
