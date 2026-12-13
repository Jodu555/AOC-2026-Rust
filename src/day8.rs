use std::{assert_eq, fs::read_to_string};

pub fn run(silence: bool) {
    let input = read_to_string("input-day8.txt").unwrap();

    let example_input = "Seed: abcde
Password start: 60
Password length: 8";

    //Part 1
    assert_eq!(
        parse_input(example_input),
        CryptSearch {
            seed: "abcde".to_string(),
            password_start: 60,
            password_length: 8
        }
    );
    assert_eq!(part1(example_input), "dceacbed");
    let res_part1 = part1(&input);
    if !silence {
        println!("Part 1: {}", res_part1);
    }

    //Part 2
    assert_eq!(part2(example_input), "edebcaac");
    let res_part2 = part2(&input);
    if !silence {
        println!("Part 2: {}", res_part2);
    }
}

#[derive(Debug, PartialEq)]
struct CryptSearch {
    seed: String,
    password_start: usize,
    password_length: usize,
}

fn parse_input(input: &str) -> CryptSearch {
    let mut seed: &str = &"".to_string();
    let mut password_start: usize = 0;
    let mut password_length: usize = 0;
    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        let line = line.trim();
        if let Some(rest) = line.split_once("Seed: ") {
            seed = rest.1;
        }
        if let Some(rest) = line.split_once("Password start: ") {
            password_start = rest.1.parse().unwrap();
        }
        if let Some(rest) = line.split_once("Password length: ") {
            password_length = rest.1.parse().unwrap();
        }
    }
    CryptSearch {
        seed: seed.to_string(),
        password_start,
        password_length,
    }
}

fn solve(chars: &mut Vec<char>, step: usize, required_length: usize) {
    if chars.len() >= required_length {
        return;
    }

    let start = step - 1;
    let end = start + step;

    let reversed: Vec<char> = chars[start..end].iter().rev().copied().collect();

    chars.extend(reversed);

    solve(chars, step + 1, required_length);
}

fn part1(input: &str) -> String {
    let search = parse_input(&input);

    let required_length = search.password_start - 1 + search.password_length;

    let mut chars: Vec<char> = search.seed.chars().collect();

    solve(&mut chars, 1, required_length);

    let final_password: String = chars
        [search.password_start - 1..search.password_start - 1 + search.password_length]
        .iter()
        .collect();

    final_password
}

fn char_at(seed: &[char], mut index: u128) -> char {
    let seed_len = seed.len() as u128;

    while index >= seed_len {
        let mut low = 1u128;
        let mut high = 1u128;

        //Finding the upper bounds
        while seed_len + high * (high + 1) / 2 <= index {
            high *= 2;
        }

        //Binary search the correct step
        while low < high {
            let mid = low + (high - low) / 2;
            let length = seed_len + mid * (mid + 1) / 2;

            if length > index {
                high = mid;
            } else {
                low = mid + 1;
            }
        }

        let step = low;

        //Length before this step started
        let start = seed_len + step * (step - 1) / 2;

        let offset = index - start;

        //Mapping index back to orgiginal char
        index = 2 * step - 2 - offset;
    }

    seed[index as usize]
}

fn part2(input: &str) -> String {
    let search = parse_input(&input);

    let seed: Vec<char> = search.seed.chars().collect();

    let password_start = search.password_start as u128 + 100_000_000_000_000u128;

    let final_password: String = (0..search.password_length)
        .map(|i| char_at(&seed, password_start - 1 + i as u128))
        .collect();

    final_password
}
