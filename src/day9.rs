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
    // println!("Part 1: {}", part1(&input));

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
    dbg!(&input);
    let board = parse_input(&input);
    dbg!(&board);
    0
}

fn parse_input(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().map(Tile::from_char).collect())
        .collect()
}
