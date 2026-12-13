use std::{assert_eq, collections::HashSet, fs::read_to_string, println};

fn test_parsing_button_variants() {
    assert_eq!(parse_button("[5]"), Button::Append(5));
    assert_eq!(parse_button("[*5]"), Button::Multiply(5));
    assert_eq!(parse_button("[/5]"), Button::Divide(5));
    assert_eq!(parse_button("[0->5]"), Button::Replace(0, 5));
    assert_eq!(parse_button("[oct]"), Button::Octal);
    assert_eq!(parse_button("[bksp]"), Button::Backspace);
}

fn test_applying_button_variants() {
    assert_eq!(apply_button(0, &Button::Append(3)), 3);

    assert_eq!(apply_button(0, &Button::Multiply(11)), 0);
    assert_eq!(apply_button(123, &Button::Multiply(11)), 1353);

    assert_eq!(apply_button(118, &Button::Divide(7)), 16);
    assert_eq!(apply_button(16, &Button::Divide(7)), 2);

    assert_eq!(apply_button(101, &Button::Replace(1, 8)), 808);
    assert_eq!(apply_button(0, &Button::Replace(0, 8)), 8);

    assert_eq!(apply_button(123, &Button::Octal), 173);
    assert_eq!(apply_button(173, &Button::Octal), 255);

    assert_eq!(apply_button(26, &Button::Backspace), 2);
    assert_eq!(apply_button(2, &Button::Backspace), 0);

    assert_eq!(apply_button(4096, &Button::Multiply(2)), 8192);
    assert_eq!(apply_button(8192, &Button::Multiply(2)), 8192);
}

pub fn run(silence: bool) {
    let input = read_to_string("input-day5.txt").unwrap();

    //Testing parsing all button variants
    test_parsing_button_variants();

    //Testing applying all button variants
    test_applying_button_variants();

    //Part 1
    assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    let res_part1 = part1(&input);
    if !silence {
        println!("Part 1: {}", res_part1);
    }

    //Part 2
    assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    let res_part2 = part2(&input);
    if !silence {
        println!("Part 2: {}", res_part2);
    }
}

#[derive(PartialEq, Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

fn parse_button(input: &str) -> Button {
    let content = input.trim_start_matches('[').trim_end_matches(']');

    match content {
        "oct" => Button::Octal,
        "bksp" => Button::Backspace,
        _ if content.starts_with('*') => Button::Multiply(
            content[1..]
                .parse()
                .expect("The Input to match the explanation"),
        ),
        _ if content.starts_with('/') => Button::Divide(
            content[1..]
                .parse()
                .expect("The Input to match the explanation"),
        ),
        _ if content.contains("->") => {
            let (from, to) = content
                .split_once("->")
                .expect("The Input to match the explanation");
            Button::Replace(
                from.parse().expect("The Input to match the explanation"),
                to.parse().expect("The Input to match the explanation"),
            )
        }
        _ => Button::Append(content.parse().expect("The Input to match the explanation")),
    }
}

const MAX_DISPLAY: u128 = 9999;

fn apply_button(value: u64, button: &Button) -> u64 {
    let result: u128 = match button {
        Button::Append(n) => format!("{}{}", value, n).parse().unwrap(),
        Button::Multiply(n) => value as u128 * *n as u128,
        Button::Divide(n) => (value / n) as u128,
        Button::Replace(from, to) => value
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap(),
        //https://internals.rust-lang.org/t/string-octal-parsing/17983
        Button::Octal => format!("{:o}", value).parse().unwrap(),
        Button::Backspace => {
            let mut string = value.to_string();
            if string.len() == 1 {
                return 0;
            }
            string = string.chars().take(string.len() - 1).collect();
            string.parse().unwrap()
        }
    };

    if result > MAX_DISPLAY {
        value
    } else {
        result as u64
    }
}

fn part1(input: &str) -> u64 {
    let buttons: Vec<Button> = input.split_whitespace().map(parse_button).collect();

    let mut reachable = HashSet::from([0]);
    let mut to_discover = HashSet::from([0]);

    for _ in 0..3 {
        let mut next_to_discover = HashSet::new();

        for value in &to_discover {
            for button in &buttons {
                next_to_discover.insert(apply_button(*value, &button));
            }
        }

        reachable.extend(&next_to_discover);
        to_discover = next_to_discover;
    }

    reachable.iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons: Vec<Button> = input.split_whitespace().map(parse_button).collect();

    let mut reachable = HashSet::from([0]);
    let mut to_discover = HashSet::from([0]);

    while !to_discover.is_empty() {
        let mut next_to_discover = HashSet::new();

        for value in &to_discover {
            for button in &buttons {
                let result = apply_button(*value, &button);
                if reachable.insert(result) {
                    next_to_discover.insert(result);
                }
            }
        }

        reachable.extend(&next_to_discover);
        to_discover = next_to_discover;
    }

    reachable.iter().sum()
}
