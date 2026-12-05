use std::{assert_eq, fs::read_to_string};

pub fn run() {
    // let input = read_to_string("input.txt").unwrap();

    //Testing parsing all button variants
    assert_eq!(parse_button("[5]"), Button::Append(5));
    assert_eq!(parse_button("[*5]"), Button::Multiply(5));
    assert_eq!(parse_button("[/5]"), Button::Divide(5));
    assert_eq!(parse_button("[0->5]"), Button::Replace(0, 5));
    assert_eq!(parse_button("[oct]"), Button::Octal);
    assert_eq!(parse_button("[bksp]"), Button::Backspace);

    //Part 1
    // println!("Part 1: {}", part1(&input));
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

fn part1(input: &str) -> i32 {
    let buttions: Vec<Button> = input.split_whitespace().map(parse_button).collect();
    0
}
