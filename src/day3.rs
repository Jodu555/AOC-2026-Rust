use std::fs::read_to_string;

pub fn run() {
    let input = read_to_string("input.txt").unwrap();

    {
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
        assert_eq!(
            part1(
                "#####
    #####
    #####
    #####
    #####"
            ),
            30
        );
        println!("Part 1: {}", part1(&input));
    }
    {}
}

fn part1(input: &str) -> i32 {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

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
