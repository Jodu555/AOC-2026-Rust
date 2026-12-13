use std::{collections::HashSet, fs::read_to_string, println};

fn test_part1() {
    assert_eq!(
        part1(
            "#...#
    .....
    .....
    .....
    #...#"
        ),
        1
    );
    assert_eq!(
        part1(
            ".#..#
    .....
    .....
    .#..#
    ....."
        ),
        1
    );
    assert_eq!(
        part1(
            ".....
    .....
    .##..
    .##..
    ....."
        ),
        1
    );
    assert_eq!(
        part1(
            "#.###
    .##.#
    ##.##
    .#.#.
    .##.#"
        ),
        1
    );
    assert_eq!(
        part1(
            "#..#
    .##.
    .##.
    #..#"
        ),
        2
    );
    assert_eq!(
        part1(
            "#...#
    .....
    ..#.#
    .....
    #.#.#"
        ),
        2
    );
    assert_eq!(
        part1(
            "#...#..
    .......
    ..#...#
    .......
    #...#..
    .......
    ..#...#"
        ),
        2
    );
    assert_eq!(
        part1(
            ".##..
    .##.#
    .....
    #.##.
    ..##."
        ),
        2
    );
    assert_eq!(
        part1(
            "#.#.#
    .....
    #.#.#
    .....
    #.#.#"
        ),
        5
    );
}

fn test_part2() {
    assert_eq!(
        part2(
            "#...#
.....
.....
.....
#...#"
        ),
        1
    );
    assert_eq!(
        part2(
            ".#...
....#
.....
#....
...#."
        ),
        1
    );
    assert_eq!(
        part2(
            "..#..
.....
#...#
.....
..#.."
        ),
        1
    );
    assert_eq!(
        part2(
            "....#..
.......
#......
.......
......#
.......
..#...."
        ),
        1
    );
    assert_eq!(
        part2(
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
        ),
        6
    );
    assert_eq!(
        part2(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
        ),
        6
    );
    assert_eq!(
        part2(
            "#.###
.##.#
##.##
.#.#.
.##.#"
        ),
        5
    );
    assert_eq!(
        part2(
            "#######
#######
#######
#######
#######
#######
#######"
        ),
        196
    );
}

pub fn run(silence: bool) {
    let input = read_to_string("input-day3.txt").unwrap();
    //Part 1
    test_part1();
    let res_part1 = part1(&input);
    if !silence {
        println!("Part 1: {}", res_part1);
    }

    //Part 2
    test_part2();
    let res_part2 = part2(&input);
    if !silence {
        println!("Part 2: {}", res_part2);
    }
}

fn part2(input: &str) -> i32 {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let mut trees = Vec::new();

    for (row, line) in grid.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell == b'#' {
                trees.push((col as i32, row as i32));
            }
        }
    }

    let mut found_squares: HashSet<[(i32, i32); 4]> = HashSet::new();

    let tree_set: HashSet<(i32, i32)> = trees.iter().copied().collect();

    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let (ax, ay) = trees[i];
            let (bx, by) = trees[j];

            let dx = bx - ax;
            let dy = by - ay;

            let rotations = [(-dy, dx), (dy, -dx)];

            for (rx, ry) in rotations.iter() {
                let c = (bx + rx, by + ry);
                let d = (ax + rx, ay + ry);

                if tree_set.contains(&c) && tree_set.contains(&d) {
                    let mut corners = [(ax, ay), (bx, by), c, d];
                    corners.sort_unstable();

                    found_squares.insert(corners);
                }
            }
        }
    }
    found_squares.len().try_into().unwrap()
}

fn part1(input: &str) -> i32 {
    let grid: Vec<&[u8]> = input
        .lines()
        .map(|line| line.trim())
        .map(str::as_bytes)
        .collect();

    let height = grid.len();
    let width = grid[0].len();

    let mut count = 0;

    for row in 0..height {
        for col in 0..width {
            if grid[row][col] != b'#' {
                continue;
            }
            let max_size = (height - row - 1).min(width - col - 1);
            for size in 1..=max_size {
                let top_right = grid[row][col + size];
                let bottom_left = grid[row + size][col];
                let bottom_right = grid[row + size][col + size];

                if top_right == b'#' && bottom_left == b'#' && bottom_right == b'#' {
                    count += 1;
                }
            }
        }
    }

    count
}
