use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, i64 as nom_i64},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::delimited,
};

use itertools::Itertools;
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Debug, Hash)]
enum Op {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal,
    Backspace,
}

#[derive(Clone, PartialEq, PartialOrd, Eq, Ord, Debug, Hash)]
struct FancyMicrowave {
    value: i64,
    safeguard: bool,
}

impl FancyMicrowave {
    pub fn new(safeguard: bool) -> FancyMicrowave {
        FancyMicrowave {
            value: 0,
            safeguard,
        }
    }

    pub fn value(&self) -> i64 {
        self.value
    }

    pub fn press(&mut self, op: Op) {
        let next = match op {
            Op::Append(x) => {
                if self.value == 0 {
                    x
                } else {
                    self.value * 10 + x
                }
            }
            Op::Multiply(x) => self.value * x,
            Op::Divide(x) => self.value / x,
            Op::Replace(from, to) => self
                .value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Op::Octal => format!("{:o}", self.value).parse().unwrap(),
            Op::Backspace => {
                let mut digits = self.value.to_string();
                digits.pop();
                if digits.is_empty() {
                    0
                } else {
                    digits.parse().unwrap()
                }
            }
        };

        if next <= 9999 {
            self.value = next;
        }
    }
}

fn op(input: &str) -> IResult<&str, Op> {
    alt((
        (char('*'), nom_i64).map(|(_, x)| Op::Multiply(x)),
        (char('/'), nom_i64).map(|(_, x)| Op::Divide(x)),
        (nom_i64, tag("->"), nom_i64).map(|(x, _, y)| Op::Replace(x, y)),
        tag("oct").map(|_| Op::Octal),
        tag("bksp").map(|_| Op::Backspace),
        nom_i64.map(|x| Op::Append(x)),
    ))
    .parse(input)
}

fn bracketed(input: &str) -> IResult<&str, Op> {
    delimited(char('['), op, char(']')).parse(input)
}

fn parse(input: &str) -> Result<Vec<Op>, String> {
    let (_, ids) = all_consuming(separated_list1(char(' '), bracketed))
        .parse(input.trim())
        .map_err(|e| e.to_string())?;
    Ok(ids)
}

pub fn part1(input: &str) -> Result<String, String> {
    let ops = parse(input)?;
    let mut result: HashSet<i64> = HashSet::new();

    for num_presses in 1..=3 {
        for sequence in std::iter::repeat_n(ops.iter(), num_presses).multi_cartesian_product() {
            let mut microwave = FancyMicrowave::new(false);
            for &op in sequence {
                microwave.press(op);
            }
            result.insert(microwave.value());
        }
    }

    Ok(result.iter().sum::<i64>().to_string())
}

fn recurse(result: &mut HashSet<i64>, ops: &[Op], microwave: FancyMicrowave) {
    if result.insert(microwave.value()) {
        for &op in ops {
            let mut microwave = microwave.clone();
            microwave.press(op);
            recurse(result, ops, microwave);
        }
    }
}

pub fn part2(input: &str) -> Result<String, String> {
    let ops = parse(input)?;
    let mut result: HashSet<i64> = HashSet::new();
    let microwave = FancyMicrowave::new(true);
    recurse(&mut result, &ops, microwave);
    Ok(result.iter().sum::<i64>().to_string())
}
