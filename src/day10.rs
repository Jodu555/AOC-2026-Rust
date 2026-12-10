use std::{
    assert_eq,
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fs::read_to_string,
    panic,
};

const EXAMPLE: &str = "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

pub fn run() {
    assert_eq!(part1(EXAMPLE), 28);
    assert_eq!(part2(EXAMPLE), 21);

    let input = read_to_string("input.txt").unwrap();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Wall, //crystal
    Path,
    Shelter,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
impl Direction {
    fn all() -> [Direction; 4] {
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
    }
}

#[derive(Debug, Clone)]
struct Region {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
    robots: Vec<usize>,
    shelters: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct State {
    robots: Vec<usize>,
}

fn part1(input: &str) -> i64 {
    parse_input(input)
        .iter()
        .map(|region| {
            region
                .robots
                .iter()
                .map(|&robot| bfs(region, robot))
                .sum::<i64>()
        })
        .product()
}

fn part2(input: &str) -> i64 {
    parse_input(input).iter().map(solve).product()
}

fn parse_input(input: &str) -> Vec<Region> {
    let normalize_line_breaks = input.replace("\r\n", "\n");

    normalize_line_breaks
        .trim()
        .split("\n\n")
        .map(parse_region)
        .collect()
}

fn parse_region(input: &str) -> Region {
    let lines: Vec<&str> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();

    let height = lines.len();
    let width = lines[0].len();

    let mut tiles = Vec::new();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (y, line) in lines.iter().enumerate() {
        for (x, char) in line.chars().enumerate() {
            let index = y * width + x; // Thanks Daniel Shiffman for hammering this in my brain :)

            match char {
                '#' => {
                    tiles.push(Tile::Wall);
                }
                '.' => tiles.push(Tile::Path),
                '@' => {
                    robots.push(index);
                    tiles.push(Tile::Path);
                }
                'S' => {
                    shelters.push(index);
                    tiles.push(Tile::Shelter);
                }
                _ => panic!("Unkown tile for char: {}", char),
            }
        }
    }

    assert_eq!(robots.len(), shelters.len(), "Every Robot has a shelter ?");

    Region {
        width,
        height,
        tiles,
        robots,
        shelters,
    }
}

// A* over the positions of all robots.
fn solve(region: &Region) -> i64 {
    let initial = State {
        robots: region.robots.clone(),
    };

    // Entries are (estimated total, steps so far, state).
    let mut queue = BinaryHeap::new();
    let mut visited: HashMap<State, i64> = HashMap::new();

    visited.insert(initial.clone(), 0);
    queue.push((Reverse(heuristic(&initial, region)), 0, initial));

    let directions = Direction::all();

    while let Some((_, steps, state)) = queue.pop() {
        if is_finish(&state, region) {
            return steps;
        }

        for &direction in &directions {
            let next_state = move_robots(&state, direction, region);
            let next_steps = steps + 1;

            if visited
                .get(&next_state)
                .is_some_and(|&best| best <= next_steps)
            {
                continue;
            }

            visited.insert(next_state.clone(), next_steps);

            let estimate = next_steps + heuristic(&next_state, region);
            queue.push((Reverse(estimate), next_steps, next_state));
        }
    }

    panic!("No possible solution found for region");
}

fn heuristic(state: &State, region: &Region) -> i64 {
    state
        .robots
        .iter()
        .map(|&robot| bfs(region, robot))
        .max()
        .unwrap_or(0)
}

fn bfs(region: &Region, start: usize) -> i64 {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    visited.insert(start);
    queue.push_back((start, 0));

    let directions = Direction::all();

    while let Some((position, steps)) = queue.pop_front() {
        if region.tiles[position] == Tile::Shelter {
            return steps;
        }

        for &direction in &directions {
            if let Some(next_position) = neighbour(position, direction, region) {
                if visited.insert(next_position) {
                    queue.push_back((next_position, steps + 1));
                }
            }
        }
    }

    panic!("No path to a shelter");
}

fn is_finish(state: &State, region: &Region) -> bool {
    state
        .robots
        .iter()
        .all(|&position| region.tiles[position] == Tile::Shelter)
}

fn neighbour(current: usize, direction: Direction, region: &Region) -> Option<usize> {
    let x = current % region.width;
    let y = current / region.width;

    let next_position = match direction {
        Direction::Up if y > 0 => current - region.width,
        Direction::Down if y + 1 < region.height => current + region.width,
        Direction::Left if x > 0 => current - 1,
        Direction::Right if x + 1 < region.width => current + 1,
        _ => return None,
    };

    //Cannot go ontop of Wall (Crystal)
    if region.tiles[next_position] == Tile::Wall {
        return None;
    }

    Some(next_position)
}

fn move_robots(state: &State, direction: Direction, region: &Region) -> State {
    let robots = state
        .robots
        .iter()
        .map(|&robot| neighbour(robot, direction, region).unwrap_or(robot))
        .collect();

    State { robots }
}
