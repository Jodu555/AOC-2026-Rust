use std::{collections::HashMap, dbg, fs::read_to_string};

fn main() {
    let input = read_to_string("input.txt").unwrap();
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

    let mut sorted_map = map.iter().collect::<Vec<_>>();
    sorted_map.sort_by(|a, b| b.1.cmp(a.1));

    // first3 for part1 and last3 for part2

    let first3 = sorted_map.iter().take(3).collect::<Vec<_>>();
    let last3 = sorted_map.iter().rev().take(3).collect::<Vec<_>>();

    let mut count = 1;

    // first3 for part1 and last3 for part2
    for (value, _) in last3.iter() {
        let value = value.parse::<i32>().unwrap();
        count *= value;
    }

    dbg!(count);
}
