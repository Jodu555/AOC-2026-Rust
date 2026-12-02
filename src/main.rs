use std::{assert_eq, collections::HashMap, dbg, fs::read_to_string, println};

fn main() {
    let input = read_to_string("input.txt").unwrap();

    // assert_eq!(part1("obbvb"), 16);
    // assert_eq!(part1("roygbv"), 11);
    // assert_eq!(part1("vbgyor"), 30);
    // assert_eq!(part1("vvvvvv"), 35);
    // println!("Part 1: {}", part1(&input));

    assert_eq!(part2("rybryb"), 32);
    assert_eq!(part2("vrvbvg"), 33);
    assert_eq!(part2("groovyyoyo"), 55);
    assert_eq!(part2("roygbvroygbvroygbv"), 103);
    println!("Part 2: {}", part2(&input));
}

/**
 * roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
 * ^    ^    ^    ^    ^
 *      ^    ^    ^    ^
 *      5    5    5    5
 */

fn color_to_number(letter: char) -> i32 {
    match letter {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Invalid letter"),
    }
}

fn part2(input: &str) -> i32 {
    println!("-----------------------------------------------");
    println!("-----------------------------------------------");
    println!("-----------------------------------------------");
    println!("Input: {}", input);

    let mut counts = [0; 6];
    for letter in input.chars() {
        counts[color_to_number(letter) as usize - 1] += 1;
    }

    dbg!(&counts);

    let mut position: i32 = 1;
    while counts.iter().sum::<i32>() > 0 {
        let current = (position - 1) % 6 + 1;

        let mut best_distance = 0;
        let mut best_color = 0;

        for color in 1..=6 {
            let index = color as usize - 1;

            // Is this color still available?
            if counts[index] == 0 {
                continue;
            }

            let distance = (color - current + 5) % 6 + 1;

            if distance > best_distance {
                best_distance = distance;
                best_color = color;
            }
        }
        counts[best_color as usize - 1] -= 1;
        position += best_distance;

        dbg!(current, best_color, best_distance, position, counts);
    }

    position - 1
}

fn part1(input: &str) -> i32 {
    println!("-----------------------------------------------");
    println!("-----------------------------------------------");
    println!("-----------------------------------------------");
    println!("Input: {}", input);
    let letters = input
        .split("")
        .filter(|x| x.len() > 0)
        .collect::<Vec<&str>>();

    let mut position: i32 = 1;
    for mut letter in letters.iter() {
        println!("----------");
        letter = &letter;
        let target = match letter {
            &"r" => 1,
            &"o" => 2,
            &"y" => 3,
            &"g" => 4,
            &"b" => 5,
            &"v" => 6,
            _ => panic!("Invalid letter"),
        };

        let current = (position - 1) % 6 + 1;

        let mut distance = (target - current + 6) % 6;

        if distance == 0 {
            distance = 6;
        }

        dbg!(position, letter, target, current, distance);
        position += distance;
    }

    position - 1
}
