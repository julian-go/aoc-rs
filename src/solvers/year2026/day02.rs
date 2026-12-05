use core::panic;
use nom::{
    IResult, Parser, character::complete::anychar, combinator::all_consuming, multi::many1,
    multi::separated_list1,
};
use std::{collections::HashMap, hash::Hash};

const NUM_COLOURS: usize = 6;

fn parse_char(input: &str) -> IResult<&str, i64> {
    let (input, c) = anychar.parse(input)?;
    let value = match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected"),
    };
    Ok((input, value))
}

fn parse(input: &str) -> Result<Vec<i64>, String> {
    let (_, ids) = all_consuming(many1(parse_char))
        .parse(input.trim())
        .map_err(|e| e.to_string())?;
    Ok(ids)
}

pub fn part1(input: &str) -> Result<String, String> {
    let program = parse(input)?;
    let mut current = 0;
    let mut result = 0;

    for &next in &program {
        let dist = next - current;
        current = next;
        result += if dist <= 0 {
            dist + NUM_COLOURS as i64
        } else {
            dist
        };
    }

    Ok(result.to_string())
}

pub fn part2(input: &str) -> Result<String, String> {
    let program = parse(input)?;
    let mut counts: [i64; NUM_COLOURS] = [0; NUM_COLOURS];
    for &i in &program {
        counts[i as usize] += 1;
    }

    let mut current = 0;
    let mut result = 0;

    while counts.iter().any(|&c| c > 0) {
        for offset in (1..=NUM_COLOURS).rev() {
            let next = (current + offset) % NUM_COLOURS;
            if counts[next] > 0 {
                result += offset;
                current = next;
                counts[next] -= 1;
                break;
            }
        }
    }

    Ok(result.to_string())
}
