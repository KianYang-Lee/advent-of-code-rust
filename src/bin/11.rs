use std::collections::BTreeMap;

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

const BIG: i64 = 1_000_000_000_000_000_000;

pub fn part_two(input: &str) -> Option<i64> {
    let parsed = parse(input);
    let mut rows: Vec<(i64, i64, i64)> = vec![(-BIG, BIG, 1)];
    for line in parsed {
        let mut marks: BTreeMap<i64, i64> = BTreeMap::new();
        for &(lo, high, count) in &rows {
            let (pass, fail): ((i64, i64), (i64, i64)) = match line.cond {
                None => ((lo, high), (1, 0)),
                Some(Cond::LesserThan(n)) => ((lo, high.min(n - 1)), (lo.max(n), high)),
                Some(Cond::GreaterThan(n)) => ((lo.max(n + 1), high), (lo, high.min(n))),
            };

            // fail: stays where it is
            if fail.0 <= fail.1 {
                *marks.entry(fail.0).or_insert(0) += count;
                *marks.entry(fail.1 + 1).or_insert(0) -= count;
            }

            // pass: moves first, then the same two marks
            if pass.0 <= pass.1 {
                let (a, b) = match line.op {
                    Op::Add(x) => (pass.0 + x, pass.1 + x),
                    Op::Sub(x) => (x - pass.1, x - pass.0),
                };
                *marks.entry(a).or_insert(0) += count;
                *marks.entry(b + 1).or_insert(0) -= count;
            }
        }

        let points: Vec<(i64, i64)> = marks.into_iter().collect();
        let mut new_rows = Vec::new();
        let mut total = 0;
        for w in points.windows(2) {
            let (pos, change) = w[0];
            let (next_pos, _) = w[1];
            total += change;
            if total != 0 {
                new_rows.push((pos, next_pos - 1, total));
            }
        }

        rows = new_rows;
    }
    let answer = rows
        .iter()
        .find(|&&(lo, hi, _)| lo <= 2026 && 2026 <= hi)
        .map(|&(_, _, count)| count)
        .unwrap_or(0);
    Some(answer)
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
        assert_eq!(result, Some(40));
    }
}
