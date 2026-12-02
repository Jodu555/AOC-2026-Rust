use std::{assert_eq, collections::HashMap, dbg, fs::read_to_string, println};

fn main() {
    let input = read_to_string("input.txt").unwrap();

    assert_eq!(part1("obbvb"), 16);
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
    println!("Part 1: {}", part1(&input));
}

/**
 * roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
 * ^    ^    ^    ^    ^
 *      ^    ^    ^    ^
 *      5    5    5    5
 */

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
