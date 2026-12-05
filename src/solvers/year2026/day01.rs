use nom::{
    IResult, Parser,
    character::complete::{i64 as nom_i64, line_ending, one_of},
    combinator::all_consuming,
    multi::separated_list1,
};
use std::{collections::HashMap, hash::Hash};

fn parse_id(input: &str) -> IResult<&str, i64> {
    let (input, id) = nom_i64.parse(input)?;
    Ok((input, id))
}

fn parse(input: &str) -> Result<Vec<i64>, String> {
    let (_, ids) = all_consuming(separated_list1(line_ending, parse_id))
        .parse(input.trim())
        .map_err(|e| e.to_string())?;
    Ok(ids)
}

pub fn part1(input: &str) -> Result<String, String> {
    let ids = parse(input)?;

    let mut id_count = HashMap::new();

    for &id in &ids {
        *id_count.entry(id).or_default() += 1;
    }

    let mut id_count: Vec<(i64, i32)> = id_count.into_iter().collect();
    id_count.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));
    let result: i64 = id_count.into_iter().take(3).map(|(id, _)| id).product();

    Ok(result.to_string())
}

pub fn part2(input: &str) -> Result<String, String> {
    let ids = parse(input)?;

    let mut id_count = HashMap::new();

    for &id in &ids {
        *id_count.entry(id).or_default() += 1;
    }

    let mut id_count: Vec<(i64, i32)> = id_count.into_iter().collect();
    id_count.sort_unstable_by_key(|&(_, count)| count);
    let result: i64 = id_count.into_iter().take(3).map(|(id, _)| id).product();

    Ok(result.to_string())
}
