use core::panic;
use std::{assert_eq, collections::VecDeque, dbg, fs::read_to_string, vec};

pub fn run() {
    let input = read_to_string("input.txt").unwrap();

    //     let small_example_pt1 = "\
    // F-7
    // |#|
    // L-J";

    //     let big_example_pt1 = "\
    // ..........
    // .|.F..|...
    // ..|....-..
    // ...L.F-..J
    // L...#...-.
    // .....-...|
    // ..7#L..|..
    // |.........
    // ..||..-.-.
    // ..........";

    //     //Part 1
    //     assert_eq!(part1(&small_example_pt1), 50104);
    //     assert_eq!(part1(&big_example_pt1), 1853455);
    //     println!("Part 1: {}", part1(&input));

    let small_example_pt2 = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    let big_example_pt2 = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    //Part 2
    assert_eq!(part2(&small_example_pt2), 662985);
    assert_eq!(part2(&big_example_pt2), 2663193);
    println!("Part 2: {}", part2(&input));
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn all() -> Vec<Direction> {
        vec![
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Trace {
    Vertical,
    Horizontal,
    F,
    Seven,
    L,
    J,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Obstruction,
    Unkown,
    Trace(Trace),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Obstruction,
    Trace(Trace),
}

impl Trace {
    fn base_cost(self) -> i64 {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::F => 5,
            Trace::Seven => 7,
            Trace::L => 11,
            Trace::J => 13,
        }
    }

    fn connections(self) -> [Direction; 2] {
        match self {
            Trace::Vertical => [Direction::Up, Direction::Down],
            Trace::Horizontal => [Direction::Left, Direction::Right],
            Trace::F => [Direction::Down, Direction::Right],
            Trace::Seven => [Direction::Down, Direction::Left],
            Trace::L => [Direction::Up, Direction::Right],
            Trace::J => [Direction::Up, Direction::Left],
        }
    }
    fn all() -> Vec<Trace> {
        vec![
            Trace::Vertical,
            Trace::Horizontal,
            Trace::F,
            Trace::Seven,
            Trace::L,
            Trace::J,
        ]
    }
}

impl Tile {
    fn from_char(c: char) -> Tile {
        match c {
            '#' => Tile::Obstruction,
            '.' => Tile::Unkown,
            '|' => Tile::Trace(Trace::Vertical),
            '-' => Tile::Trace(Trace::Horizontal),
            'F' => Tile::Trace(Trace::F),
            '7' => Tile::Trace(Trace::Seven),
            'L' => Tile::Trace(Trace::L),
            'J' => Tile::Trace(Trace::J),
            _ => panic!("Invalid tile: {}", c),
        }
    }
}

fn part1(input: &str) -> i64 {
    let board = parse_input(&input);
    // dbg!(&board);
    let mut possibillities = initialize_possibillities(&board);
    // dbg!(&possibillities);

    solve_board(&mut possibillities);
    // dbg!(&possibillities);

    let printing_time = calculate_printing_time(&possibillities);

    printing_time
}

fn calculate_printing_time(possibillities: &[Vec<Vec<Shape>>]) -> i64 {
    let mut total = 0;

    for (row, line) in possibillities.iter().enumerate() {
        for (col, options) in line.iter().enumerate() {
            if let [Shape::Trace(trace)] = options.as_slice() {
                let pos_factor = 1 + row as i64 + 1000 * col as i64;
                total += trace.base_cost() * pos_factor;
            }
        }
    }
    total
}

fn parse_input(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().map(Tile::from_char).collect())
        .collect()
}

fn initialize_possibillities(board: &[Vec<Tile>]) -> Vec<Vec<Vec<Shape>>> {
    board
        .iter()
        .map(|row| {
            row.iter()
                .map(|tile| match tile {
                    Tile::Obstruction => vec![Shape::Obstruction],
                    Tile::Unkown => Trace::all().into_iter().map(Shape::Trace).collect(),
                    Tile::Trace(trace) => vec![Shape::Trace(*trace)],
                })
                .collect()
        })
        .collect()
}

fn neighbor(
    row: usize,
    col: usize,
    direction: Direction,
    height: usize,
    width: usize,
) -> Option<(usize, usize)> {
    match direction {
        Direction::Up if row > 0 => Some((row - 1, col)),
        Direction::Down if row + 1 < height => Some((row + 1, col)),
        Direction::Left if col > 0 => Some((row, col - 1)),
        Direction::Right if col + 1 < width => Some((row, col + 1)),
        _ => None,
    }
}

fn solve_board(possibillities: &mut Vec<Vec<Vec<Shape>>>) {
    let height = possibillities.len();
    let width = possibillities[0].len();

    let directions = Direction::all();

    loop {
        let previous = possibillities.clone();
        let mut changed = false;

        for row in 0..height {
            for col in 0..width {
                let valid: Vec<Shape> = previous[row][col]
                    .iter()
                    .copied()
                    .filter(|&current| {
                        directions.iter().all(|&direction| {
                            match neighbor(row, col, direction, height, width) {
                                None => !connects(current, direction),
                                Some((nr, nc)) => previous[nr][nc].iter().any(|&neighbor_shape| {
                                    compatible(current, neighbor_shape, direction)
                                }),
                            }
                        })
                    })
                    .collect();
                if valid != previous[row][col] {
                    changed = true;
                    possibillities[row][col] = valid;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn compatible(current: Shape, neighbor: Shape, direction: Direction) -> bool {
    connects(current, direction) == connects(neighbor, opposite(direction))
}

fn connects(shape: Shape, direction: Direction) -> bool {
    match shape {
        Shape::Obstruction => false,
        Shape::Trace(trace) => trace.connections().contains(&direction),
    }
}

fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::Up => Direction::Down,
        Direction::Down => Direction::Up,
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
    }
}

fn part2(input: &str) -> i64 {
    let board = parse_input(&input);
    // dbg!(&board);
    let mut possibillities = initialize_possibillities(&board);
    // dbg!(&possibillities);

    let solution = search_one_loop(possibillities).expect("No valid one-loop solving found");

    let printing_time = calculate_printing_time(&solution);

    printing_time
}

fn search_one_loop(mut possibillities: Vec<Vec<Vec<Shape>>>) -> Option<Vec<Vec<Vec<Shape>>>> {
    if !propagate(&mut possibillities) {
        return None;
    }

    if !can_still_form_one_loop(&possibillities) {
        return None;
    }

    let mut best: Option<(usize, usize)> = None;
    let mut min_options = usize::MAX;

    for row in 0..possibillities.len() {
        for col in 0..possibillities[row].len() {
            let count = possibillities[row][col].len();

            if count > 1 && count < min_options {
                min_options = count;
                best = Some((row, col))
            }
        }
    }

    let Some((row, col)) = best else {
        return if is_one_loop(&possibillities) {
            Some(possibillities)
        } else {
            None
        };
    };

    let options = possibillities[row][col].clone();

    for option in options {
        let mut branch = possibillities.clone();
        branch[row][col] = vec![option];

        if let Some(solution) = search_one_loop(branch) {
            return Some(solution);
        }
    }

    //None of the options produced a valid loop :/
    None
}

fn is_one_loop(possibillities: &[Vec<Vec<Shape>>]) -> bool {
    let height = possibillities.len();
    let width = possibillities[0].len();

    let directions = Direction::all();

    let mut active = 0;
    let mut start = None;

    for row in 0..height {
        for col in 0..width {
            if possibillities[row][col][0] != Shape::Obstruction {
                active += 1;
                if start.is_none() {
                    start = Some((row, col))
                }
            }
        }
    }

    let Some(start) = start else {
        return false;
    };

    let mut visited = vec![vec![false; width]; height];

    let mut queue = VecDeque::new();

    queue.push_back(start);

    visited[start.0][start.1] = true;

    let mut reached = 1;

    while let Some((row, col)) = queue.pop_front() {
        let current = possibillities[row][col][0];

        for &direction in &directions {
            if !connects(current, direction) {
                continue;
            }

            let Some((nr, nc)) = neighbor(row, col, direction, height, width) else {
                return false;
            };

            let next = possibillities[nr][nc][0];

            if !connects(next, opposite(direction)) {
                return false;
            }

            if !visited[nr][nc] {
                visited[nr][nc] = true;
                reached += 1;
                queue.push_back((nr, nc));
            }
        }
    }

    reached == active
}

fn can_still_form_one_loop(possibillities: &[Vec<Vec<Shape>>]) -> bool {
    let height = possibillities.len();
    let width = possibillities[0].len();

    let directions = Direction::all();

    let mut active = 0;
    let mut start = None;

    for row in 0..height {
        for col in 0..width {
            if possibillities[row][col][0] != Shape::Obstruction {
                active += 1;
                if start.is_none() {
                    start = Some((row, col))
                }
            }
        }
    }

    let Some(start) = start else {
        return false;
    };

    let mut visited = vec![vec![false; width]; height];

    let mut queue = VecDeque::new();

    queue.push_back(start);

    visited[start.0][start.1] = true;

    let mut reached = 1;

    while let Some((row, col)) = queue.pop_front() {
        for &direction in &directions {
            let Some((nr, nc)) = neighbor(row, col, direction, height, width) else {
                continue;
            };

            if visited[nr][nc] {
                continue;
            }

            let possible = possibillities[row][col]
                .iter()
                .any(|&current| connects(current, direction))
                && possibillities[nr][nc]
                    .iter()
                    .any(|&current| connects(current, opposite(direction)));

            if possible {
                visited[nr][nc] = true;
                reached += 1;
                queue.push_back((nr, nc));
            }
        }
    }

    if reached != active {
        return false;
    }

    !has_inner_closed_loop(possibillities)
}

fn has_inner_closed_loop(possibillities: &[Vec<Vec<Shape>>]) -> bool {
    let height = possibillities.len();
    let width = possibillities[0].len();

    let directions = Direction::all();

    let mut graph = vec![vec![Vec::new(); width]; height];
    let mut active = 0;

    for row in 0..height {
        for col in 0..width {
            if possibillities[row][col][0] == Shape::Obstruction {
                continue;
            }

            active += 1;

            for &direction in &directions {
                let Some((nr, nc)) = neighbor(row, col, direction, height, width) else {
                    continue;
                };

                let forced = possibillities[row][col]
                    .iter()
                    .all(|&shape| connects(shape, direction));

                if forced {
                    graph[row][col].push((nr, nc));
                }
            }
        }
    }

    let mut visited = vec![vec![false; width]; height];

    for row in 0..height {
        for col in 0..width {
            if visited[row][col] || graph[row][col].is_empty() {
                continue;
            }

            let mut queue = VecDeque::new();
            queue.push_back((row, col));
            visited[row][col] = true;

            let mut component_size = 0;
            let mut all_degree_two = true;

            while let Some((r, c)) = queue.pop_front() {
                component_size += 1;
                if graph[r][c].len() != 2 {
                    all_degree_two = false;
                }

                for &(nr, nc) in &graph[r][c] {
                    if !visited[nr][nc] {
                        visited[nr][nc] = true;
                        queue.push_back((nr, nc));
                    }
                }
            }
            if all_degree_two && component_size < active {
                return true;
            }
        }
    }
    false
}

fn propagate(possibillities: &mut Vec<Vec<Vec<Shape>>>) -> bool {
    let height = possibillities.len();
    let width = possibillities[0].len();

    let directions = Direction::all();

    loop {
        let previous = possibillities.clone();
        let mut changed = false;

        for row in 0..height {
            for col in 0..width {
                let valid: Vec<Shape> = previous[row][col]
                    .iter()
                    .copied()
                    .filter(|&current| {
                        directions.iter().all(|&direction| {
                            match neighbor(row, col, direction, height, width) {
                                None => !connects(current, direction),
                                Some((nr, nc)) => previous[nr][nc].iter().any(|&neighbor_shape| {
                                    compatible(current, neighbor_shape, direction)
                                }),
                            }
                        })
                    })
                    .collect();
                if valid.is_empty() {
                    return false;
                }
                if valid != previous[row][col] {
                    changed = true;
                    possibillities[row][col] = valid;
                }
            }
        }
        if !changed {
            break;
        }
    }
    true
}
