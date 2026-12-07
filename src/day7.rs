use std::{
    collections::{HashMap, HashSet},
    format,
    fs::read_to_string,
    matches,
};

pub fn run() {
    let input = read_to_string("input.txt").unwrap();
    //Part 1
    part1_and_2(&input);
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
                x.parse().map_err(|_| format!("Invalid x: {x}"))?,
                y.parse().map_err(|_| format!("Invalid y: {y}"))?,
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

        if name == "VHMPWK" || name == "JKFRJW" {
            println!("FOUND DEFINITION: {name} -> {instruction:?}");
        }

        // Handle duplicate locations.
        match instructions.get(name) {
            Some(Instruction::At(old_x, old_y)) => {
                match &instruction {
                    Instruction::At(new_x, new_y) => {
                        if old_x != new_x || old_y != new_y {
                            return Err(format!("Conflicting absolute coordinates for {name}"));
                        }
                    }
                    _ => {
                        // Keep existing absolute coordinates.
                    }
                }
            }

            Some(_) => {
                if matches!(instruction, Instruction::At(_, _)) {
                    // Absolute coordinates override relative definitions.
                    instructions.insert(name.to_string(), instruction);
                }
            }

            None => {
                instructions.insert(name.to_string(), instruction);
            }
        }
    }

    Ok(instructions)
}

fn resolve(
    name: &str,
    instructions: &HashMap<String, Instruction>,
    cache: &mut HashMap<String, Coordinates>,
    visiting: &mut HashSet<String>,
) -> Result<Coordinates, String> {
    if let Some(&coords) = cache.get(name) {
        return Ok(coords);
    }

    //Detecting circular dependency resolution
    if !visiting.insert(name.to_string()) {
        return Err(format!("Circular dependency detected at {name}"));
    }

    let instruction = instructions
        .get(name)
        .ok_or_else(|| format!("Unkown location not found {name}"))?
        .clone();

    let result = match instruction {
        Instruction::At(x, y) => Ok((x, y)),
        Instruction::Offset(origin, dx, dy) => {
            let (x, y) = resolve(&origin, instructions, cache, visiting)?;
            Ok((x + dx, y + dy))
        }
        Instruction::Between(a, b) => {
            let (ax, ay) = resolve(&a, instructions, cache, visiting)?;

            let (bx, by) = resolve(&b, instructions, cache, visiting)?;

            let x_sum = ax + bx;
            let y_sum = ay + by;

            if x_sum % 2 != 0 || y_sum % 2 != 0 {
                Err(format!("Midpoint between {a} and {b} is not divisible"))
            } else {
                Ok((x_sum / 2, y_sum / 2))
            }
        }
    };

    visiting.remove(name);

    let coords = result?;

    cache.insert(name.to_string(), coords);

    Ok(coords)
}

fn find_dependents(target: &str, instructions: &HashMap<String, Instruction>) {
    let mut found = HashSet::new();
    let mut queue = vec![target.to_string()];

    while let Some(current) = queue.pop() {
        for (name, instruction) in instructions {
            let depends_on = match instruction {
                Instruction::At(_, _) => false,
                Instruction::Offset(origin, _, _) => origin == &current,
                Instruction::Between(a, b) => a == &current || b == &current,
            };

            if depends_on && found.insert(name.clone()) {
                println!("{name} depends on {current}");
                queue.push(name.clone());
            }
        }
    }
}

fn part1_and_2(input: &str) -> String {
    println!("Input lines: {}", input.lines().count());
    println!("Input bytes: {}", input.len());

    let instructions = parse_input(&input).unwrap();

    find_dependents("VHMPWK", &instructions);
    find_dependents("JKFRJW", &instructions);

    // let mut cache: HashMap<String, Coordinates> = HashMap::new();
    // let mut visiting: HashSet<String> = HashSet::new();

    // // dbg!(instructions);

    // let shovel = resolve("SHOVEL", &instructions, &mut cache, &mut visiting).unwrap();

    // cache.clear();
    // visiting.clear();

    // let x = resolve("X", &instructions, &mut cache, &mut visiting).unwrap();

    // dbg!(shovel);
    // dbg!(x);

    // format!(
    //     "Shovel coords: {}, {} \n X marks the spot: {}, {}",
    //     shovel.0, shovel.1, x.0, x.1
    // )
    "".to_string()
}
