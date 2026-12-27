use std::collections::HashSet;

advent_of_code::solution!(5);

#[derive(Debug)]
enum Button {
    Append(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|token| {
            let t = token.trim_matches(|c| c == '[' || c == ']');
            match t {
                "oct" => Button::Oct,
                "bksp" => Button::Bksp,
                _ if let Some((a, b)) = t.split_once("->") => {
                    Button::Replace(a.to_string(), b.to_string())
                }
                _ if let Some(a) = t.strip_prefix('/') => Button::Div(a.parse().unwrap()),
                _ if let Some(a) = t.strip_prefix('*') => Button::Mul(a.parse().unwrap()),
                s => Button::Append(s.to_string()),
            }
        })
        .collect()
}

fn press(value: u64, button: &Button) -> u64 {
    match button {
        Button::Bksp => value / 10,
        Button::Mul(v) => value * v,
        Button::Div(v) => value / v,
        Button::Replace(a, b) => value.to_string().replace(a, b).parse().unwrap(),
        Button::Append(s) => (value.to_string() + s).parse::<u64>().unwrap(),
        Button::Oct => format!("{value:o}").parse::<u64>().unwrap(),
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse(input);
    // holds the values reached at the current number of presses.
    let mut level = vec![0u64];
    // holds every value reached, starting with 0 from the empty sequence.
    let mut seen = HashSet::from([0u64]);

    for _ in 0..3 {
        let mut next: Vec<u64> = Vec::new();
        for val in level {
            for btn in &parsed {
                let val = press(val, btn);
                seen.insert(val);
                next.push(val);
            }
        }

        level = next;
    }

    Some(seen.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let parsed = parse(input);
    let mut level = vec![0u64];
    let mut seen = HashSet::from([0u64]);

    while !level.is_empty() {
        let mut next: Vec<u64> = Vec::new();

        for val in level {
            for btn in &parsed {
                let val = press(val, btn);
                if val > 9999 {
                    continue;
                }
                if seen.insert(val) {
                    next.push(val);
                }
            }
        }

        level = next;
    }

    Some(seen.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
