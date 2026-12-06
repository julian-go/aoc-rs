use nom::{
    IResult, Parser,
    character::complete::{anychar, line_ending},
    combinator::all_consuming,
    error::{Error, ErrorKind},
    multi::many1,
    multi::separated_list1,
};

#[derive(Clone, Copy, PartialEq, PartialOrd, Eq, Ord, Debug, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard,
}

type Barcode = Vec<Color>;

fn parse_char(input: &str) -> IResult<&str, Color> {
    let (input, c) = anychar.parse(input)?;
    let value = match c {
        'r' => Color::Red,
        'o' => Color::Orange,
        'y' => Color::Yellow,
        'g' => Color::Green,
        'b' => Color::Blue,
        'v' => Color::Violet,
        '?' => Color::Wildcard,
        _ => return Err(nom::Err::Error(Error::new(input, ErrorKind::Char))),
    };
    Ok((input, value))
}

fn parse(input: &str) -> Result<Vec<Barcode>, String> {
    let (_, ids) = all_consuming(separated_list1(line_ending, many1(parse_char)))
        .parse(input.trim())
        .map_err(|e| e.to_string())?;
    Ok(ids)
}

fn try_length(barcode: &[Color], length: usize) -> bool {
    let mut instructions = vec![Color::Wildcard; length];
    for (i, &color) in barcode.iter().enumerate() {
        let current_color = &mut instructions[i % length];
        match (color, *current_color) {
            (Color::Wildcard, _) => {}
            (a, Color::Wildcard) => *current_color = a,
            (a, b) if a == b => {}
            _ => return false,
        }
    }
    true
}

fn solve(barcode: &[Color]) -> usize {
    (1..=barcode.len())
        .find(|&length| try_length(barcode, length))
        .unwrap_or(barcode.len())
}

pub fn part1(input: &str) -> Result<String, String> {
    let barcodes = parse(input)?;
    Ok(barcodes.iter().map(|b| solve(b)).sum::<usize>().to_string())
}

pub fn part2(input: &str) -> Result<String, String> {
    let barcodes = parse(input)?;
    let barcode = barcodes.concat();
    Ok(solve(&barcode).to_string())
}
