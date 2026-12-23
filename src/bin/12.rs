use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

advent_of_code::solution!(12, 1);

type Table = [[Option<u64>; 4]; 4]; // table[from][to]

fn parse_mundane_room(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|x| x.chars().collect()).collect()
}

fn parse_name_room(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|x| x.chars().collect()).collect()
}

fn parse_region(input: &str) -> (char, (Vec<Vec<char>>, Vec<Vec<char>>)) {
    let mut lines = input.split("\n\n");
    let name = lines.next().unwrap();
    let name_index = name.find('"').unwrap();
    let name = &name[name_index + 1..name_index + 2];

    let name_room = parse_name_room(lines.next().unwrap());
    let mundane_room = parse_mundane_room(lines.next().unwrap());

    (name.parse().unwrap(), (name_room, mundane_room))
}

fn parse(input: &str) -> HashMap<char, (Vec<Vec<char>>, Vec<Vec<char>>)> {
    input.split("\n\n\n").map(parse_region).collect()
}

fn mundane_table(grid: &[Vec<char>]) -> Table {
    let mut table: Table = [[None; 4]; 4];
    let n = grid.len();
    let m = n / 2;
    let up_door = (0, m);
    let right_door = (m, n - 1);
    let down_door = (n - 1, m);
    let left_door = (m, 0);

    for (i, &start_door) in [up_door, right_door, down_door, left_door]
        .iter()
        .enumerate()
    {
        for (j, &end_door) in [up_door, right_door, down_door, left_door]
            .iter()
            .enumerate()
        {
            let d = bfs(grid, start_door, end_door);
            table[i][j] = d;
        }
    }

    table
}

fn bfs(grid: &[Vec<char>], start: (usize, usize), end: (usize, usize)) -> Option<u64> {
    let mut lookup_dist: HashMap<(usize, usize), u64> = HashMap::new();
    let mut queue = VecDeque::new();
    lookup_dist.insert(start, 0);
    queue.push_back(start);

    while let Some((r, c)) = queue.pop_front() {
        if r == end.0 && c == end.1 {
            return Some(lookup_dist[&(r, c)]);
        }

        let d = lookup_dist[&(r, c)];
        // NOTE: guardrail before moving
        let mut neighbours = Vec::new();
        if r > 0 {
            neighbours.push((r - 1, c));
        }
        if c + 1 < grid[0].len() {
            neighbours.push((r, c + 1));
        }
        if r + 1 < grid.len() {
            neighbours.push((r + 1, c));
        }
        if c > 0 {
            neighbours.push((r, c - 1));
        }

        for (nr, nc) in neighbours {
            if grid[nr][nc] == '#' {
                continue;
            }

            if lookup_dist.contains_key(&(nr, nc)) {
                continue;
            }

            lookup_dist.insert((nr, nc), d + 1);
            queue.push_back((nr, nc));
        }
    }

    None
}

fn dijkstra(
    grid: &[Vec<char>],
    tables: &HashMap<char, Table>,
    start: (usize, usize, usize),
    end: (usize, usize, usize),
) -> Option<u64> {
    // (row, column, from_door)
    let mut dist: HashMap<(usize, usize, usize), u64> = HashMap::new();
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0u64, start))); // (distance, place) smallest comes out first
    dist.insert(start, 0);
    while let Some(Reverse((d, place))) = heap.pop() {
        // 1. if this d is bigger than dist[place], skip it: an old, worse entry
        if d > dist[&place] {
            continue;
        }
        // 2. if place == end, return Some(d)
        if place == end {
            return Some(d);
        }

        let (r, c, door) = place;
        let name = grid[r][c];
        let table = tables[&name];
        // 3. hop 1: the other 3 doors of this room, cost from tables
        for d2 in 0..4 {
            if d2 == door {
                continue;
            }
            if let Some(cost) = table[door][d2] {
                let next = (r, c, d2);
                let nd = d + cost;

                // Improve if can
                if dist.get(&next).map_or(true, |&old| nd < old) {
                    dist.insert(next, nd);
                    heap.push(Reverse((nd, next)));
                }
            }
        }
        // 4. hop 2: into the neighbour, cost 1
        //    for each: if the new distance beats dist (or dist has nothing): update dist, push
        let n = grid.len();
        let (nr, nc) = match door {
            0 if r > 0 => (r - 1, c), // UP
            1 if c + 1 < n => (r, c + 1),
            2 if r + 1 < n => (r + 1, c),
            3 if c > 0 => (r, c - 1),
            _ => continue,
        };
        let next = (nr, nc, (door + 2) % 4); // always land on the opposite facing door
        let nd = d + 1;

        // Improve if can
        if dist.get(&next).map_or(true, |&old| nd < old) {
            dist.insert(next, nd);
            heap.push(Reverse((nd, next)));
        }
    }

    None
}

pub fn part_one(input: &str) -> Option<u64> {
    let rooms = parse(input);

    // round 0: a table for every room, from its mundane diagram
    let mut tables = rooms
        .iter()
        .map(|(&name, (_, mundane))| (name, mundane_table(mundane)))
        .collect();

    for _ in 0..8 {
        let mut next: HashMap<char, Table> = HashMap::new();
        for (&name, (grid, _)) in &rooms {
            let n = grid.len();
            let m = n / 2;
            // 1. the 4 door places of this big room: (0, m, 0), (m, n-1, 1), ...
            let doors = [(0, m, 0), (m, n - 1, 1), (n - 1, m, 2), (m, 0, 3)];
            // 2. a fresh table, [[None; 4]; 4]
            let mut table: [[Option<u64>; 4]; 4] = [[None; 4]; 4];
            // 3. for every a, b: table[a][b] = dijkstra(grid, &tables, doors[a], doors[b])
            for a in 0..4 {
                for b in 0..4 {
                    table[a][b] = dijkstra(grid, &tables, doors[a], doors[b])
                }
            }
            // 4. next.insert(name, table)
            next.insert(name, table);
        }
        tables = next;
    }

    // final: room T's grid, using the round-8 tables
    // dijkstra from T's left door place to its right door place
    let t_grid = &rooms[&'T'].0;
    let n = t_grid.len();
    let m = n / 2;

    dijkstra(t_grid, &tables, (m, 0, 3), (m, n -1, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
