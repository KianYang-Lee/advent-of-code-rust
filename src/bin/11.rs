advent_of_code::solution!(11);

#[derive(Debug)]
enum Op {
    Add(i64),
    Sub(i64),
}

#[derive(Debug)]
enum Cond {
    GreaterThan(i64),
    LesserThan(i64),
}

#[derive(Debug)]
struct Line {
    op: Op,
    cond: Option<Cond>,
}

fn parse_op(s: &str) -> Op {
    let stripped = s.strip_prefix("acc = acc + ");
    if let Some(n) = stripped {
        Op::Add(n.parse::<i64>().unwrap())
    } else {
        let n = s
            .strip_prefix("acc = ")
            .unwrap()
            .strip_suffix(" - acc")
            .unwrap();
        Op::Sub(n.parse::<i64>().unwrap())
    }
}

fn parse_line(line: &str) -> Line {
    let splitted = line.split_once(" if ");
    match splitted {
        Some((op, cond)) => {
            let op = parse_op(op);
            let cond: Cond = if let Some(stripped) = cond.strip_prefix("acc > ") {
                Cond::GreaterThan(stripped.parse::<i64>().unwrap())
            } else {
                let stripped = cond.strip_prefix("acc < ").unwrap();
                Cond::LesserThan(stripped.parse::<i64>().unwrap())
            };
            Line {
                op,
                cond: Some(cond),
            }
        }
        None => {
            let op = parse_op(line);
            Line { op, cond: None }
        }
    }
}

fn parse(input: &str) -> Vec<Line> {
    input.lines().map(parse_line).collect()
}

pub fn part_one(input: &str) -> Option<i64> {
    let lines = parse(input);
    let mut acc = 2026;

    for line in lines {
        let should_run: bool = match line.cond {
            None => true,
            Some(Cond::GreaterThan(n)) => acc > n,
            Some(Cond::LesserThan(n)) => acc < n,
        };

        if should_run {
            if let Op::Add(n) = line.op {
                acc += n;
            } else if let Op::Sub(n) = line.op {
                acc = n - acc;
            }
        }
    }

    Some(acc)
}

pub fn part_two(input: &str) -> Option<i64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
