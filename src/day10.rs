use std::{
    assert_eq,
    collections::{HashSet, VecDeque},
    dbg,
    fs::read_to_string,
    panic,
};

pub fn run() {
    let input = read_to_string("input.txt").unwrap();

    {
        let region = parse_region(
            "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################",
        );

        // dbg!(&region);
        let result = solve(&region);
        // dbg!(result);
        assert_eq!(result, 28);
    }

    println!("Part 1: {}", part1(&input));

    // println!("Part 2: {}", part2(&input));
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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State {
    robots: Vec<usize>,
}

fn part1(input: &str) -> i64 {
    let regions = parse_input(input);
    let mut result = 1_i64;

    for (i, region) in regions.iter().enumerate() {
        let walkable = region
            .tiles
            .iter()
            .filter(|&&tile| tile != Tile::Wall)
            .count();

        println!(
            "Region {}: {}x{}, {} walkable tiles, {} robots, {} shelters",
            i + 1,
            region.width,
            region.height,
            walkable,
            region.robots.len(),
            region.shelters.len()
        );

        let steps = solve(region);

        println!("Region {} solved: {} steps", i + 1, steps);

        result *= steps;
    }

    result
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

fn solve(region: &Region) -> i64 {
    let mut explored = 0_usize;
    let mut initial = State {
        robots: region.robots.clone(),
    };

    initial.robots.sort_unstable();

    let mut queue: VecDeque<(State, i64)> = VecDeque::new();

    let mut visited: HashSet<State> = HashSet::new();

    queue.push_back((initial.clone(), 0));

    visited.insert(initial);

    let directions = Direction::all();

    while let Some((state, steps)) = queue.pop_front() {
        explored += 1;

        if explored % 100_000 == 0 {
            println!(
                "Explored: {}, Visited: {}, Queue: {}, Steps: {}",
                explored,
                visited.len(),
                queue.len(),
                steps
            );
        }

        if is_finish(&state, region) {
            return steps;
        }

        for robot_index in 0..state.robots.len() {
            for &direction in &directions {
                if let Some(next_state) = move_robot(&state, robot_index, direction, region) {
                    if visited.insert(next_state.clone()) {
                        queue.push_back((next_state, steps + 1));
                    }
                }
            }
        }
    }

    panic!("No possible solution found for region");
}

fn is_finish(state: &State, region: &Region) -> bool {
    state
        .robots
        .iter()
        .all(|&position| region.tiles[position] == Tile::Shelter)
}

fn move_robot(
    state: &State,
    robot_index: usize,
    direction: Direction,
    region: &Region,
) -> Option<State> {
    let current = state.robots[robot_index];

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

    //Cannot go ontop of or below another robot
    if state.robots.contains(&next_position) {
        return None;
    }
    let mut new_state = state.clone();

    new_state.robots[robot_index] = next_position;

    new_state.robots.sort_unstable();

    Some(new_state)
}
