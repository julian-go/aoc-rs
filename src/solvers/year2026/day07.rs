use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, i64 as nom_i64, line_ending},
    combinator::all_consuming,
    multi::separated_list1,
};

use std::collections::HashMap;

#[derive(Clone, PartialEq, PartialOrd, Eq, Ord, Debug, Hash)]
enum Op {
    At(String, i64, i64),
    From(String, i64, i64, String),
    Between(String, String, String),
}

fn ident(input: &str) -> IResult<&str, &str> {
    alpha1(input)
}

fn op(input: &str) -> IResult<&str, Op> {
    alt((
        (ident, tag(" is at "), nom_i64, char(','), nom_i64)
            .map(|(a, _, x, _, y)| Op::At(a.to_string(), x, y)),
        (
            ident,
            tag(" is "),
            nom_i64,
            char(','),
            nom_i64,
            tag(" from "),
            ident,
        )
            .map(|(a, _, x, _, y, _, b)| Op::From(a.to_string(), x, y, b.to_string())),
        (ident, tag(" is between "), alpha1, tag(" and "), alpha1)
            .map(|(a, _, b, _, c)| Op::Between(a.to_string(), b.to_string(), c.to_string())),
    ))
    .parse(input)
}

fn parse(input: &str) -> Result<Vec<Op>, String> {
    let (_, ids) = all_consuming(separated_list1(line_ending, op))
        .parse(input.trim())
        .map_err(|e| e.to_string())?;
    Ok(ids)
}

fn find_item(input: &str, item: &str) -> Result<(i64, i64), String> {
    let ops = parse(input)?;
    let mut coordinates: HashMap<String, (i64, i64)> = HashMap::new();

    while !coordinates.contains_key(item) {
        for op in &ops {
            match op {
                Op::At(a, x, y) => {
                    coordinates.insert(a.clone(), (*x, *y));
                }
                Op::From(a, x, y, b) => {
                    if let Some((bx, by)) = coordinates.get(b) {
                        coordinates.insert(a.clone(), (x + bx, y + by));
                    }
                }
                Op::Between(a, b, c) => {
                    if let (Some((bx, by)), Some((cx, cy))) =
                        (coordinates.get(b), coordinates.get(c))
                    {
                        coordinates.insert(a.clone(), ((bx + cx) / 2, (by + cy) / 2));
                    }
                }
            }
        }
    }
    Ok(*coordinates.get(item).unwrap())
}

pub fn part1(input: &str) -> Result<String, String> {
    let (x, y) = find_item(input, "SHOVEL")?;
    Ok(format!("{x},{y}").to_string())
}

pub fn part2(input: &str) -> Result<String, String> {
    // doesnt work yet...
    let (x, y) = find_item(input, "X")?;
    Ok(format!("{x},{y}").to_string())
}
