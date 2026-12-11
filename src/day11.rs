use std::{assert_eq, format, fs::read_to_string};

pub fn run() {
    let input = read_to_string("input.txt").unwrap();

    {
        let tokens = tokenize("acc = acc + -3 if acc < 100").unwrap();
        assert_eq!(tokens.len(), 9);

        let input = "acc = acc + 10";
        assert_eq!(part1(input), 2036);

        let input = "acc = 3000 - acc";
        assert_eq!(part1(input), 974);

        let input = "acc = acc + 10 if acc < 3000";
        assert_eq!(part1(input), 2036);

        let input = "acc = acc + 10 if acc > 3000";
        assert_eq!(part1(input), 2026);
    }

    println!("Part 1: {}", part1(&input));
    // println!("Part 2: {}", part2(&input));
}
#[derive(Debug)]
enum Token {
    Acc,
    Equals,
    Plus,
    Minus,
    If,
    Less,
    Greater,
    Number(i64),
}

fn tokenize(line: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();

    for part in line.split_whitespace() {
        let token = match part {
            "acc" => Token::Acc,
            "=" => Token::Equals,
            "+" => Token::Plus,
            "-" => Token::Minus,
            "if" => Token::If,
            "<" => Token::Less,
            ">" => Token::Greater,
            number => {
                let value = number
                    .parse::<i64>()
                    .map_err(|_| format!("Invlaid token: {number}"))?;
                Token::Number(value)
            }
        };
        tokens.push(token);
    }
    Ok(tokens)
}

#[derive(Debug)]
enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

#[derive(Debug)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

#[derive(Debug)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

fn parse_instructions(tokens: &[Token]) -> Result<Instruction, String> {
    // Assign operation     If Statement included
    if tokens.len() != 5 && tokens.len() != 9 {
        return Err("Invalid instruction length".to_string());
    }

    let operation = match &tokens[..5] {
        [
            Token::Acc,
            Token::Equals,
            Token::Acc,
            Token::Plus,
            Token::Number(value),
        ] => Operation::Add(*value),
        [
            Token::Acc,
            Token::Equals,
            Token::Number(value),
            Token::Minus,
            Token::Acc,
        ] => Operation::SubtractFrom(*value),
        _ => return Err("Invalid operation".to_string()),
    };

    let condition = if tokens.len() == 9 {
        match &tokens[5..] {
            [Token::If, Token::Acc, Token::Less, Token::Number(value)] => {
                Some(Condition::LessThan(*value))
            }
            [Token::If, Token::Acc, Token::Greater, Token::Number(value)] => {
                Some(Condition::GreaterThan(*value))
            }
            _ => return Err("Invalid operation".to_string()),
        }
    } else {
        None
    };

    Ok(Instruction {
        operation,
        condition,
    })
}

fn execute_program(program: &[Instruction], initial_acc: i64) -> i64 {
    let mut acc = initial_acc;

    for instruction in program {
        if condition_true(&instruction.condition, acc) {
            acc = match instruction.operation {
                Operation::Add(value) => acc + value,
                Operation::SubtractFrom(value) => value - acc,
            };
        }
    }

    acc
}

fn condition_true(condition: &Option<Condition>, acc: i64) -> bool {
    match condition {
        None => true,
        Some(Condition::LessThan(value)) => acc < *value,
        Some(Condition::GreaterThan(value)) => acc > *value,
    }
}

fn part1(input: &str) -> i64 {
    let program: Result<Vec<Instruction>, String> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let tokens = tokenize(line)?;
            parse_instructions(&tokens).map_err(|e| format!("Error Parsing '{line}': {e}"))
        })
        .collect();

    execute_program(&program.unwrap(), 2026)
}
