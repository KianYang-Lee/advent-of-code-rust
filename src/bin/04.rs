advent_of_code::solution!(4);

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn works(barcode: &[char], p: usize) -> bool {
    let mut seen: Vec<Option<char>> = vec![None; p];

    for (i, &c) in barcode.iter().enumerate() {
        if c == '?' {
            continue;
        }

        let group = i % p;
        match seen[group] {
            None => seen[group] = Some(c),
            Some(prev) if prev != c => return false,
            Some(_) => {}
        }
    }

    true
}

/// 1. Parse each line into a Vec<char>.
/// 2. works(barcode, p): one Option<char> per group (or a set), returning false on a conflict.
/// 3. For each barcode, take the smallest p in 1..=n that works.
/// 4. Add them up.
pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse(input);

    let mut count = 0;

    for line in parsed {
        let n = line.len();
        for p in 1..=n {
            if works(&line, p) {
                count += p;
                break;
            }
        }
    }

    Some(count as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let parsed: Vec<char> = input.replace("\n", "").chars().collect();
    let n = parsed.len();
    for p in 1..=n {
        if works(&parsed, p) {
            return Some(p.try_into().unwrap());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(16));
    }
}
