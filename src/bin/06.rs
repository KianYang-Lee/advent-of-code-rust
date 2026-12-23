use std::collections::{HashMap, HashSet};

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
    let adj= parse(input);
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

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
