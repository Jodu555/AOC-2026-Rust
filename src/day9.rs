use core::panic;
use std::{assert_eq, dbg, fs::read_to_string, vec};

pub fn run() {
    let input = read_to_string("input.txt").unwrap();

    let small_example = "\
F-7
|#|
L-J";

    let big_example = "\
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

    //Part 1
    assert_eq!(part1(&small_example), 50104);
    assert_eq!(part1(&big_example), 1853455);
    println!("Part 1: {}", part1(&input));

    //Part 2
    // println!("Part 2: {}", part2(&input));
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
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

    let directions = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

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
