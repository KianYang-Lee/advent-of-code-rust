use std::collections::HashMap;

advent_of_code::solution!(7);

#[derive(Debug)]
enum Def {
    At(i64, i64),
    From(String, i64, i64),
    Between(String, String),
}

fn parse(input: &str) -> HashMap<String, Def> {
    input
        .lines()
        .map(|x| {
            let (symbol, def) = x.split_once(" is ").unwrap();
            let def: Def = match def {
                _ if let Some(s) = def.strip_prefix("at ") => {
                    let (x, y) = s.split_once(",").unwrap();
                    Def::At(x.parse().unwrap(), y.parse().unwrap())
                }
                _ if let Some(s) = def.strip_prefix("between ") => {
                    let (from, to) = s.split_once(" and ").unwrap();
                    Def::Between(from.to_string(), to.to_string())
                }
                _ if let Some((coordinates, symbol)) = def.split_once(" from ") => {
                    let (x, y) = coordinates.split_once(',').unwrap();
                    Def::From(symbol.to_string(), x.parse().unwrap(), y.parse().unwrap())
                }
                _ => {
                    panic!("not supported");
                }
            };

            (symbol.to_string(), def)
        })
        .collect()
}

fn locate(name: &str, defs: &HashMap<String, Def>) -> (i64, i64) {
    match &defs[name] {
        Def::At(x, y) => (*x, *y),
        Def::Between(from, to) => {
            let (from_x, from_y) = locate(&from, defs);
            let (to_x, to_y) = locate(&to, defs);
            (((  from_x + to_x ) ) / 2, ((from_y + to_y) / 2))

        },
        Def::From(from, dx, dy) => {
            let (x, y) = locate(from, defs);
            (x + dx, y + dy)
        },
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let parsed = parse(input);
    let (x, y) = locate("SHOVEL", &parsed);
    Some(format!("{x},{y}"))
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
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
