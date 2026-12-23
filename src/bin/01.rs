use std::collections::BTreeMap;

advent_of_code::solution!(1);

type Parsed = Vec<u64>;

fn parse(input: &str) -> Parsed {
    let mut map = BTreeMap::new();
    for line in input.lines() {
        let parsed = line.parse::<u64>().unwrap();
        map.entry(parsed).and_modify(|v| *v += 1).or_insert(1u32);
    }
    let mut pair_list = map.into_iter().collect::<Vec<_>>();
    pair_list.sort_by_key(|(_, v)| *v);
    pair_list.into_iter().map(|(k, _)| k).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse(input);
    let len = parsed.len();
    let v = parsed[len - 1] * parsed[len - 2] * parsed[len - 3];
    Some(v)
}

pub fn part_two(input: &str) -> Option<u64> {
    let parsed = parse(input);
    Some(parsed[0] * parsed[1] * parsed[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
