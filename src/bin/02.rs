advent_of_code::solution!(2);

type Parsed = Vec<char>;

fn _arithmetic(input: &str) -> Option<u64> {
    let idx = |c| "roygbv".find(c).unwrap() as u64;
    let (_, total) = parse(input).into_iter().fold((0, 0), |(cur, total), c| {
        let next = idx(c);
        let dist = (next + 6 - cur - 1) % 6 + 1; // 1..=6, never 0
        (next, total + dist)
    });
    Some(total)
}

fn parse(input: &str) -> Parsed {
    input.lines().next().unwrap().chars().collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    // let mut cycle = ['r', 'o', 'y', 'g', 'b', 'v'].into_iter().cycle();
    // cycle.next().unwrap();
    // let mut steps = 0;
    // let parsed = parse(input);
    // for x in parsed {
    //     steps += 1;
    //     while cycle.next().unwrap() != x {
    //         steps += 1;
    //     }
    // }

    // Some(steps)
    //
    let mut cycle = ['r', 'o', 'y', 'g', 'b', 'v'].into_iter().cycle();
    // start at first
    cycle.next().unwrap();
    let mut steps = 0u64;
    let parsed = parse(input);

    // loop through the parsed input / instruction
    for next in parsed {
        steps += 1;

        // walk until you reach the instruction
        while cycle.next().unwrap() != next {
            steps += 1;
        }
    }

    Some(steps)
}

/// 1. Count what each move loses compared with a full 6. A move to the same colour is 6. A move to the colour one behind is 5, so it loses 1. Two behind loses 2. So:
///
/// total = 6 × (number of instructions) − (everything lost along the way)
///
/// 2. The robot only ever moves backwards around the loop. Greedy always picks the nearest colour behind it that still has instructions, and it uses up its current colour before moving on. Once a colour is used up, the robot never comes back to it. In rybryb:
///
/// r  r  b  b  y  y
/// 0  0  2  0  2  0   ← how far behind each move is (what it loses)
///
/// 3. So everything lost is just how far the robot swept backwards in total. It starts at r and moves back through the loop: r → v → b → g → y → o. It stops at the last colour it reaches, and it never goes all the way around again. If the program has any o, the robot ends up at o, which is 5 steps behind red:
///
/// total = 6n − 5
///
/// That's your one-liner. It doesn't matter which other colours are missing, because skipping a colour still covers the same backward distance.
///
/// Without an o, it gives the wrong answer. The robot stops sooner, so less is lost. Check it against the puzzle's examples:
fn _shortcut_incorrect(input: &str) -> Option<u64> {
    Some(parse(input).len() as u64 * 6 - 5)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = [0u64; 6];
    for c in parse(input) {
        counts["roygbv".find(c).unwrap()] += 1;
    }

    let mut cur = 0;
    let mut total = 0;

    while let Some(k) = (0..6).find(|&k| counts[(cur + 6 - k) % 6] > 0) {
        let next = (cur + 6 - k) % 6;
        total += 6 - k as u64;
        counts[next] -= 1;
        cur = next;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(55));

        let result = part_two("vrvbvg");
        assert_eq!(result, Some(33));
    }
}
