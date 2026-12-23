advent_of_code::solution!(8);

fn parse(input: &str) -> (String, usize, usize) {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start: usize = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();
    let length: usize = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();

    (seed.to_string(), start, length)
}

fn step_n(mut seed: Vec<char>, n: usize) -> Vec<char> {
    let chunk: Vec<char> = seed[(n - 1)..(2 * n - 1)].iter().rev().copied().collect();
    seed.extend(chunk);
    seed
}

fn build(input: &str, start: usize, len: usize) -> String {
    let mut seed: Vec<char> = input.lines().next().unwrap().chars().collect();

    let mut step = 1;
    while seed.len() < start - 1 + len {
        seed = step_n(seed, step);
        step += 1;
    }

    seed.into_iter().collect()
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, len) = parse(input);
    let passwd = build(&seed, start, len);
    Some(passwd[start -1..start -1 + len].to_string())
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
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
