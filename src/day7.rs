use std::{collections::HashMap, fmt::format, format, fs::read_to_string};

pub fn run() {
    let input = read_to_string("input.txt").unwrap();
    //Part 1
    part1(&input);

    //Part 2
    // test_part2();
    // println!("Part 2 Tests Passed!");
    // println!("Part 2: {}", part2(&input));
}

#[derive(Debug, Clone, PartialEq)]
enum Instruction {
    At(i64, i64),
    Offset(String, i64, i64),
    Between(String, String),
}

type Coordinates = (i64, i64);

fn parse_input(input: &str) -> Result<HashMap<String, Instruction>, String> {
    let mut instructions = HashMap::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let (name, description) = line
            .split_once(" is ")
            .ok_or_else(|| format!("Invalid instruction: {line}"))?;

        let instruction = if let Some(coords) = description.strip_prefix("at ") {
            let (x, y) = coords
                .split_once(',')
                .ok_or("Invalid absolute coordinates")?;

            Instruction::At(
                x.parse()
                    .map_err(|_| format!("Invalid x coordinate: {x}"))?,
                y.parse()
                    .map_err(|_| format!("Invalid y coordinate: {y}"))?,
            )
        } else if let Some(rest) = description.strip_prefix("between ") {
            let (a, b) = rest
                .split_once(" and ")
                .ok_or("Invalid between instruction")?;
            Instruction::Between(a.to_string(), b.to_string())
        } else {
            let (offset, origin) = description
                .split_once(" from ")
                .ok_or_else(|| format!("Invalid offset instruction: {line}"))?;
            let (dx, dy) = offset.split_once(',').ok_or("Invalid offset coordinates")?;

            Instruction::Offset(
                origin.to_string(),
                dx.parse().map_err(|_| format!("Invalid dx: {dx}"))?,
                dy.parse().map_err(|_| format!("Invalid dy: {dy}"))?,
            )
        };
        if (instructions.insert(name.to_string(), instruction).is_none()) {
            return Err(format!("Duplicate location: {name}"));
        }
    }

    Ok(instructions)
}

fn part1(input: &str) -> i64 {
    let instructions = parse_input(&input);

    dbg!(instructions);
    0
}
