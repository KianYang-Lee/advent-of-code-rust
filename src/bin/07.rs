use std::collections::HashMap;

advent_of_code::solution!(7);

#[derive(Debug)]
enum Def {
    At(i64, i64),
    From(String, i64, i64),
    Between(String, String),
}

fn parse(input: &str) -> Vec<(String, Def)> {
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

fn parse_map(input: &str) -> HashMap<String, Def> {
    parse(input).into_iter().collect()
}

fn locate(name: &str, defs: &HashMap<String, Def>) -> (i64, i64) {
    match &defs[name] {
        Def::At(x, y) => (*x, *y),
        Def::Between(from, to) => {
            let (from_x, from_y) = locate(&from, defs);
            let (to_x, to_y) = locate(&to, defs);
            ((from_x + to_x) / 2, ((from_y + to_y) / 2))
        }
        Def::From(from, dx, dy) => {
            let (x, y) = locate(from, defs);
            (x + dx, y + dy)
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let parsed = parse_map(input);
    let (x, y) = locate("SHOVEL", &parsed);
    Some(format!("{x},{y}"))
}

#[derive(Debug)]
struct Lin {
    terms: HashMap<String, f64>,
    // c is constants.
    c: (f64, f64),
}

impl Lin {
    fn add_scaled(&mut self, other: &Lin, k: f64) {
        // for each (name, v) in other.terms: self.terms[name] += k * v
        //   (start from 0 if the name isn't there; remove it if it becomes ~0)
        // self.c += k * other.c   (both the x and y parts)
        for (name, v) in &other.terms {
            *self.terms.entry(name.clone()).or_insert(0.0) += k * v;
        }
        self.terms.retain(|_, v| v.abs() > 1e-9);
        self.c.0 += k * other.c.0;
        self.c.1 += k * other.c.1;
    }
}

// Change Def to a linear equation shape where RHS is 0.
fn to_equation(name: String, def: Def) -> Lin {
    match def {
        Def::At(x, y) => Lin {
            terms: HashMap::from([(name, 1.0)]),
            c: (-x as f64, -y as f64),
        },
        Def::From(from, dx, dy) => Lin {
            terms: HashMap::from([(name, 1.0), (from, -1.0)]),
            c: (-dx as f64, -dy as f64),
        },
        Def::Between(a, b) => Lin {
            terms: HashMap::from([(name, 2.0), (a, -1.0), (b, -1.0)]),
            c: (0.0, 0.0),
        },
    }
}

fn parse_vec(input: &str) -> Vec<Lin> {
    parse(input)
        .into_iter()
        .map(|(name, def)| to_equation(name, def))
        .collect()
}

/// solved: HashMap<String, Lin>       // letter → what it equals
///
/// for each equation eq:
///     // step 1: replace already-solved letters
///     for each letter n in eq that's in solved:
///         k = eq's number for n;  remove n from eq;  eq.add_scaled(&solved[n], k)
///     if eq has no letters left: continue          // nothing new
///     // step 2: make one letter the subject
///     pick a letter n with number k;  remove it
///     expr = eq scaled by -1/k                     // n = expr
///     // step 3: replace n in every earlier answer
///     for each answer in solved that contains n with number j:
///         remove n;  answer.add_scaled(&expr, j)
///     solved.insert(n, expr)
///
/// answer: solved["X"] must have no letters left → its c, rounded, is the answer
pub fn part_two(input: &str) -> Option<String> {
    let mut solved: HashMap<String, Lin> = HashMap::new();
    let eqs = parse_vec(input);
    for mut eq in eqs {
        let known: Vec<String> = eq
            .terms
            .keys()
            .filter(|&k| solved.contains_key(k))
            .cloned()
            .collect();
        for n in known {
            let k = eq.terms.remove(&n).unwrap();
            eq.add_scaled(&solved[&n], k);
        }
        if eq.terms.is_empty() {
            continue;
        }

        // step 2
        let n = eq.terms.keys().next().unwrap().clone();
        let k = eq.terms.remove(&n).unwrap();
        let mut expr = Lin {
            terms: HashMap::new(),
            c: (0.0, 0.0),
        };
        expr.add_scaled(&eq, -1.0 / k);

        // step 3
        for answer in solved.values_mut() {
            if let Some(j) = answer.terms.remove(&n) {
                answer.add_scaled(&expr, j);
            }
        }
        solved.insert(n, expr);
    }

    let lin = &solved.get(&"X".to_string())?;
    let (x, y)= lin.c;
    Some(format!("{},{}", x.round() as i64, y.round() as i64))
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
