use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{Signed, Zero};

use std::collections::{BTreeMap, HashMap};
use std::fs;

#[derive(Debug)]
enum Instruction {
    At(String, BigInt, BigInt),
    Offset(String, BigInt, BigInt, String),
    Between(String, String, String),
}

#[derive(Clone, Debug)]
struct Equation {
    // Coefficients of the location variables.
    coeffs: BTreeMap<usize, BigInt>,

    // Right-hand side: x and y coordinates.
    x: BigInt,
    y: BigInt,
}

fn parse_pair(s: &str) -> (BigInt, BigInt) {
    let (x, y) = s.split_once(',').expect("Expected x,y pair");
    (
        x.parse().expect("Invalid x coordinate"),
        y.parse().expect("Invalid y coordinate"),
    )
}

fn parse_input(input: &str) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let words: Vec<&str> = line.split_whitespace().collect();

        match words.as_slice() {
            [name, "is", "at", coordinates] => {
                let (x, y) = parse_pair(coordinates);
                instructions.push(Instruction::At((*name).to_string(), x, y));
            }

            [name, "is", offset, "from", origin] => {
                let (dx, dy) = parse_pair(offset);
                instructions.push(Instruction::Offset(
                    (*name).to_string(),
                    dx,
                    dy,
                    (*origin).to_string(),
                ));
            }

            [name, "is", "between", a, "and", b] => {
                instructions.push(Instruction::Between(
                    (*name).to_string(),
                    (*a).to_string(),
                    (*b).to_string(),
                ));
            }

            _ => panic!("Cannot parse instruction: {line}"),
        }
    }

    instructions
}

fn add_coefficient(coeffs: &mut BTreeMap<usize, BigInt>, index: usize, value: BigInt) {
    *coeffs.entry(index).or_insert_with(BigInt::zero) += value;

    if coeffs[&index].is_zero() {
        coeffs.remove(&index);
    }
}

fn make_equation(terms: &[(usize, BigInt)], x: BigInt, y: BigInt) -> Equation {
    let mut coeffs = BTreeMap::new();

    for (index, value) in terms {
        add_coefficient(&mut coeffs, *index, value.clone());
    }

    Equation { coeffs, x, y }
}

// Divide all coefficients and both right-hand sides by their common GCD.
// This keeps intermediate integers smaller.
fn normalize(row: &mut Equation) {
    let mut gcd = row.x.abs().gcd(&row.y.abs());

    for value in row.coeffs.values() {
        gcd = gcd.gcd(&value.abs());
    }

    if gcd > BigInt::from(1) {
        for value in row.coeffs.values_mut() {
            *value /= &gcd;
        }

        row.x /= &gcd;
        row.y /= &gcd;
    }
}

// Eliminate `pivot` from `row` using the corresponding basis equation.
//
// If:
//   a * pivot + ... = r
//   b * pivot + ... = s
//
// Then:
//   (b/g) * first - (a/g) * second
//
// removes the pivot exactly, where g = gcd(a,b).
fn eliminate(row: &Equation, pivot_row: &Equation, pivot: usize) -> Equation {
    let a = row.coeffs.get(&pivot).unwrap().clone();
    let b = pivot_row.coeffs.get(&pivot).unwrap().clone();

    let gcd = a.abs().gcd(&b.abs());

    let multiplier_row = &b / &gcd;
    let multiplier_pivot = &a / &gcd;

    let mut result = BTreeMap::new();

    for (index, value) in &row.coeffs {
        let new_value = value * &multiplier_row;
        add_coefficient(&mut result, *index, new_value);
    }

    for (index, value) in &pivot_row.coeffs {
        let new_value = value * &multiplier_pivot;
        add_coefficient(&mut result, *index, -new_value);
    }

    let mut result = Equation {
        coeffs: result,
        x: &row.x * &multiplier_row - &pivot_row.x * &multiplier_pivot,
        y: &row.y * &multiplier_row - &pivot_row.y * &multiplier_pivot,
    };

    normalize(&mut result);
    result
}

fn is_zero_equation(row: &Equation) -> bool {
    row.coeffs.is_empty() && row.x.is_zero() && row.y.is_zero()
}

// Solve for one target location.
fn solve_target(instructions: &[Instruction], target: &str) -> Result<(BigInt, BigInt), String> {
    let mut names = Vec::<String>::new();

    for instruction in instructions {
        match instruction {
            Instruction::At(name, _, _) => {
                names.push(name.clone());
            }
            Instruction::Offset(name, _, _, origin) => {
                names.push(name.clone());
                names.push(origin.clone());
            }
            Instruction::Between(name, a, b) => {
                names.push(name.clone());
                names.push(a.clone());
                names.push(b.clone());
            }
        }
    }

    names.sort();
    names.dedup();

    if !names.iter().any(|name| name == target) {
        return Err(format!("Location {target} does not occur in the input"));
    }

    names.retain(|name| name != target);
    names.push(target.to_string());

    let indices: HashMap<String, usize> = names
        .iter()
        .enumerate()
        .map(|(i, name)| (name.clone(), i))
        .collect();

    let target_index = *indices.get(target).unwrap();

    // Each pivot variable maps to an equation in which it is the pivot.
    let mut basis: HashMap<usize, Equation> = HashMap::new();

    for instruction in instructions {
        let mut row = match instruction {
            // A is at x,y:
            // A = (x,y)
            Instruction::At(name, x, y) => {
                let a = indices[name];
                make_equation(&[(a, BigInt::from(1))], x.clone(), y.clone())
            }

            // B is dx,dy from A:
            // B - A = (dx,dy)
            Instruction::Offset(name, dx, dy, origin) => {
                let b = indices[name];
                let a = indices[origin];

                make_equation(
                    &[(b, BigInt::from(1)), (a, BigInt::from(-1))],
                    dx.clone(),
                    dy.clone(),
                )
            }

            // C is between A and B:
            // 2C - A - B = (0,0)
            Instruction::Between(name, a, b) => {
                let c = indices[name];
                let a = indices[a];
                let b = indices[b];

                make_equation(
                    &[
                        (c, BigInt::from(2)),
                        (a, BigInt::from(-1)),
                        (b, BigInt::from(-1)),
                    ],
                    BigInt::zero(),
                    BigInt::zero(),
                )
            }
        };

        normalize(&mut row);

        // Eliminate every variable that already has a pivot equation.
        loop {
            let existing_pivot = row
                .coeffs
                .keys()
                .find(|index| basis.contains_key(index))
                .copied();

            let Some(pivot) = existing_pivot else {
                break;
            };

            let pivot_row = basis.get(&pivot).unwrap();
            row = eliminate(&row, pivot_row, pivot);
        }

        if row.coeffs.is_empty() {
            if !row.x.is_zero() || !row.y.is_zero() {
                return Err("The input equations are inconsistent".to_string());
            }

            continue;
        }

        // Prefer a non-target pivot. This leaves the target until last,
        // allowing us to determine whether it is uniquely constrained.
        let pivot = row
            .coeffs
            .keys()
            .find(|&&index| index != target_index)
            .copied()
            .or_else(|| {
                row.coeffs
                    .contains_key(&target_index)
                    .then_some(target_index)
            })
            .unwrap();

        basis.insert(pivot, row);
    }

    // The target is uniquely determined only if elimination isolates it.
    let row = basis.get(&target_index).ok_or_else(|| {
        format!(
            "{target} is underdetermined: the input does not uniquely \
                 determine its coordinates"
        )
    })?;

    if row.coeffs.len() != 1 {
        return Err(format!("{target} is not uniquely determined by the input"));
    }

    let coefficient = row.coeffs.get(&target_index).unwrap();

    let (x_remainder, x) = row.x.div_rem(coefficient);
    let (y_remainder, y) = row.y.div_rem(coefficient);

    if !x_remainder.is_zero() || !y_remainder.is_zero() {
        return Err(format!(
            "{target} has non-integer coordinates: ({}/{}, {}/{})",
            row.x, coefficient, row.y, coefficient
        ));
    }

    Ok((x, y))
}

pub fn run() {
    let input = fs::read_to_string("input.txt").expect("Could not read input.txt");

    let instructions = parse_input(&input);

    match solve_target(&instructions, "X") {
        Ok((x, y)) => {
            println!("Part 2: {x},{y}");
        }
        Err(error) => {
            eprintln!("Could not solve Part 2: {error}");
            std::process::exit(1);
        }
    }
}
