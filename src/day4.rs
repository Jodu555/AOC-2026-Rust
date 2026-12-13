use std::assert_eq;

pub fn run(silence: bool) {
    let input = std::fs::read_to_string("input-day4.txt").unwrap();

    assert_eq!(part1("rgbrgbrgbr"), 3);
    assert_eq!(part1("o??v???y"), 5);
    assert_eq!(part1("??bg?v??"), 4);
    assert_eq!(part1("??b?????"), 1);

    let res_part1 = part1(&input);
    if !silence {
        println!("Part 1: {}", res_part1);
    }

    assert_eq!(
        part1("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
        16
    );
    let long_input = input.replace('\n', "").replace('\r', "");
    let res_part2 = part1(&long_input);
    if !silence {
        println!("Part 2: {}", res_part2);
    }
}

fn part1(input: &str) -> i32 {
    let mut sum: i32 = 0;

    for line in input.lines() {
        let chars = line.as_bytes();
        let count = chars.len();
        for p in 1..=count {
            let mut slots: Vec<Option<u8>> = vec![None; p];
            let mut valid = true;

            for (i, &c) in chars.iter().enumerate() {
                if c == b'?' {
                    continue;
                }
                let slot = &mut slots[i % p];

                match *slot {
                    None => *slot = Some(c),
                    Some(exists) if exists != c => {
                        valid = false;
                        break;
                    }
                    _ => {}
                }
            }
            if valid {
                sum += p as i32;
                break;
            }
        }
    }

    sum
}
