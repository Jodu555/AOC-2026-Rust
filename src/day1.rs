use std::{collections::HashMap, fs::read_to_string, println};

pub fn run(silence: bool) {
    let input = read_to_string("input-day1.txt").unwrap();

    let res_part1 = part1(&input);
    if !silence {
        println!("Part 1: {}", res_part1);
    }

    let res_part2 = part2(&input);
    if !silence {
        println!("Part 2: {}", res_part2);
    }
}

fn parse_most_common_ids(input: &str) -> Vec<(&str, i32)> {
    let lines = input.lines();

    let mut map = HashMap::new();

    for line in lines.clone() {
        if map.contains_key(line) {
            let count = map.get_mut(line).unwrap();
            *count += 1;
        } else {
            map.insert(line, 1);
        }
    }

    let mut sorted_map = map.into_iter().collect::<Vec<_>>();
    sorted_map.sort_by(|a, b| b.1.cmp(&a.1));

    sorted_map
}

fn part1(input: &str) -> i128 {
    let most_common = parse_most_common_ids(input);

    let first3 = most_common.iter().take(3).collect::<Vec<_>>();

    let result = first3.iter().fold(1, |acc, element| {
        let value: i128 = element.0.parse().unwrap();
        acc as i128 * value
    });

    result
}

fn part2(input: &str) -> i128 {
    let most_common = parse_most_common_ids(input);
    let last3 = most_common.iter().rev().take(3).collect::<Vec<_>>();

    let result = last3.iter().fold(1, |acc, element| {
        let value: i128 = element.0.parse().unwrap();
        acc as i128 * value
    });

    result
}
