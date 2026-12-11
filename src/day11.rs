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

    {
        let input = "acc = acc + 10";
        assert_eq!(part2(input), 1);

        let input = "acc = 3000 - acc";
        assert_eq!(part2(input), 1);

        let input = "acc = acc + 10 if acc < 100";
        assert_eq!(part2(input), 1);

        let input = "acc = 3000 - acc";
        assert_eq!(part2(input), 1);
    }
    println!("Part 2: {}", part2(&input));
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
            acc = match &instruction.operation {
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

fn parse_program(input: &str) -> Result<Vec<Instruction>, String> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let tokens = tokenize(line)?;
            parse_instructions(&tokens).map_err(|e| format!("Error Parsing '{line}': {e}"))
        })
        .collect()
}

fn part1(input: &str) -> i64 {
    let program = parse_program(input).unwrap();

    execute_program(&program, 2026)
}

struct Interval {
    lo: Option<i128>,
    hi: Option<i128>,
    sign: i128,
    offset: i128,
}

fn intersect(interval: &Interval, lo: Option<i128>, hi: Option<i128>) -> Option<Interval> {
    let new_lo = match (interval.lo, lo) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, None) => a,
        (None, b) => b,
    };
    let new_hi = match (interval.hi, hi) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, None) => a,
        (None, b) => b,
    };

    if let (Some(l), Some(h)) = (new_lo, new_hi) {
        if l > h {
            return None;
        }
    }

    Some(Interval {
        lo: new_lo,
        hi: new_hi,
        sign: interval.sign,
        offset: interval.offset,
    })
}

fn split_interval(
    interval: &Interval,
    condition: &Condition,
) -> (Option<Interval>, Option<Interval>) {
    let s = interval.sign;
    let b = interval.offset;
    match condition {
        Condition::LessThan(value) => {
            let v = *value as i128;

            if s == 1 {
                let bounds = v - b;
                let yes = intersect(interval, None, Some(bounds - 1));
                let no = intersect(interval, Some(bounds), None);

                (yes, no)
            } else {
                let bounds = b - v;

                let yes = intersect(interval, Some(bounds + 1), None);
                let no = intersect(interval, None, Some(bounds));

                (yes, no)
            }
        }
        Condition::GreaterThan(value) => {
            let v = *value as i128;
            if s == 1 {
                let bounds = v - b;

                let yes = intersect(interval, Some(bounds + 1), None);
                let no = intersect(interval, None, Some(bounds));

                (yes, no)
            } else {
                let bounds = b - v;
                let yes = intersect(interval, None, Some(bounds - 1));
                let no = intersect(interval, Some(bounds), None);

                (yes, no)
            }
        }
    }
}

fn apply_operation(interval: &mut Interval, operation: &Operation) {
    match operation {
        Operation::Add(value) => {
            interval.offset += *value as i128;
        }
        Operation::SubtractFrom(value) => {
            interval.sign = -interval.sign;
            interval.offset = *value as i128 - interval.offset;
        }
    }
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_by_key(|i| (i.sign, i.offset, i.lo));

    let mut merged: Vec<Interval> = Vec::new();

    for interval in intervals {
        if let Some(last) = merged.last_mut() {
            if last.sign == interval.sign && last.offset == interval.offset {
                let overlaps = match (last.hi, interval.lo) {
                    (None, _) => true,
                    (_, None) => true,
                    (Some(hi), Some(lo)) => lo <= hi + 1,
                };

                if overlaps {
                    last.hi = match (last.hi, interval.hi) {
                        (None, _) | (_, None) => None,
                        (Some(a), Some(b)) => Some(a.max(b)),
                    };

                    continue;
                }
            }
        }

        merged.push(interval);
    }

    merged
}

fn part2(input: &str) -> i128 {
    let program = parse_program(input).unwrap();

    let mut intervals = vec![Interval {
        lo: None,
        hi: None,
        sign: 1,
        offset: 0,
    }];

    for instruction in &program {
        let mut next_intervals = Vec::new();

        for interval in intervals {
            match &instruction.condition {
                None => {
                    let mut interval = interval;

                    apply_operation(&mut interval, &instruction.operation);

                    next_intervals.push(interval);
                }
                Some(condition) => {
                    let (yes, no) = split_interval(&interval, condition);
                    if let Some(mut interval) = yes {
                        apply_operation(&mut interval, &instruction.operation);

                        next_intervals.push(interval);
                    }

                    if let Some(interval) = no {
                        next_intervals.push(interval);
                    }
                }
            }
        }
        intervals = merge_intervals(next_intervals);
    }

    let target = 2026_i128;
    let mut count = 0_i128;

    for interval in &intervals {
        let original_id = interval.sign * (target - interval.offset);

        let above_lower_bounds = interval.lo.is_none_or(|lo| original_id >= lo);

        let below_upper_bounds = interval.hi.is_none_or(|hi| original_id <= hi);

        if above_lower_bounds && below_upper_bounds {
            count += 1;
        }
    }

    count
}
