use std::{assert_eq, format, fs::read_to_string};

pub fn run(silence: bool) {
    let input = read_to_string("input-day11.txt").unwrap();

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

    let res_part1 = part1(&input);
    if !silence {
        println!("Part 1: {}", res_part1);
    }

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

    let res_part2 = part2(&input);
    if !silence {
        println!("Part 2: {}", res_part2);
    }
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

const FAR: i128 = 1 << 100;

#[derive(Debug, Clone, Copy)]
struct Segment {
    lo: i128,
    hi: i128,
    count: i128,
}

fn clip(segment: Segment, lo: i128, hi: i128) -> Option<Segment> {
    let lo = segment.lo.max(lo);
    let hi = segment.hi.min(hi);

    (lo <= hi).then_some(Segment { lo, hi, ..segment })
}

fn split_segment(
    segment: Segment,
    condition: &Option<Condition>,
) -> (Option<Segment>, Option<Segment>) {
    match condition {
        None => (Some(segment), None),
        Some(Condition::LessThan(value)) => {
            let v = *value as i128;
            (
                clip(segment, segment.lo, v - 1),
                clip(segment, v, segment.hi),
            )
        }
        Some(Condition::GreaterThan(value)) => {
            let v = *value as i128;
            (
                clip(segment, v + 1, segment.hi),
                clip(segment, segment.lo, v),
            )
        }
    }
}

fn apply_operation(segment: Segment, operation: &Operation) -> Segment {
    let Segment { lo, hi, count } = segment;

    match operation {
        Operation::Add(value) => {
            let v = *value as i128;
            Segment {
                lo: lo + v,
                hi: hi + v,
                count,
            }
        }
        Operation::SubtractFrom(value) => {
            let v = *value as i128;
            Segment {
                lo: v - hi,
                hi: v - lo,
                count,
            }
        }
    }
}

fn merge_segments(segments: &[Segment]) -> Vec<Segment> {
    let mut events = Vec::with_capacity(segments.len() * 2);

    for s in segments {
        events.push((s.lo, s.count));
        events.push((s.hi + 1, -s.count));
    }
    events.sort_unstable();

    let mut merged: Vec<Segment> = Vec::new();
    let mut count = 0_i128;

    for (i, &(position, delta)) in events.iter().enumerate() {
        count = count.checked_add(delta).expect("count overflowed i128");

        let Some(&(next, _)) = events.get(i + 1) else {
            break;
        };

        if next == position || count == 0 {
            continue;
        }

        match merged.last_mut() {
            Some(last) if last.hi + 1 == position && last.count == count => last.hi = next - 1,
            _ => merged.push(Segment {
                lo: position,
                hi: next - 1,
                count,
            }),
        }
    }

    merged
}

fn part2(input: &str) -> i128 {
    let program = parse_program(input).unwrap();

    let mut segments = vec![Segment {
        lo: -FAR,
        hi: FAR,
        count: 1,
    }];

    for instruction in &program {
        let mut next = Vec::with_capacity(segments.len() + 2);

        for &segment in &segments {
            let (run, skip) = split_segment(segment, &instruction.condition);

            next.extend(run.map(|s| apply_operation(s, &instruction.operation)));
            next.extend(skip);
        }

        segments = merge_segments(&next);
    }

    let target = 2026_i128;

    segments
        .iter()
        .find(|s| s.lo <= target && target <= s.hi)
        .map_or(0, |s| s.count)
}
