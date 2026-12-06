use nalgebra::SubTCategoryOf;
use nom::{
    IResult, Parser,
    character::complete::{line_ending, one_of},
    combinator::{all_consuming, map, map_res},
    multi::{many1, separated_list1},
};

use crate::utils::{Matrix, Vector};

trait TreeMap {
    fn is_tree(&self, row: usize, col: usize) -> bool;
}

impl TreeMap for Matrix<bool> {
    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.get((row, col)) == Some(&true)
    }
}

pub fn parse_is_tree(input: &str) -> IResult<&str, bool> {
    map(one_of("#."), |c| c == '#').parse(input)
}

pub fn parse(input: &str) -> Result<Matrix<bool>, String> {
    let (_, map) = all_consuming(map_res(
        separated_list1(line_ending, many1(parse_is_tree)),
        |lines| {
            let width = lines.first().map_or(0, std::vec::Vec::len);
            let values = lines.into_iter().flatten().collect();
            Matrix::from_vec(width, values)
        },
    ))
    .parse(input.trim())
    .map_err(|e| e.to_string())?;
    Ok(map)
}

pub fn part1(input: &str) -> Result<String, String> {
    let trees = parse(input)?;

    let mut squares = 0;

    for row in 0..trees.width() {
        for col in 0..trees.height() {
            if trees.is_tree(row, col) {
                for offset in 1..trees.width() {
                    if trees.is_tree(row + offset, col)
                        && trees.is_tree(row + offset, col + offset)
                        && trees.is_tree(row, col + offset)
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    Ok(squares.to_string())
}

fn get_subtrees(trees: &Matrix<bool>, base_x: usize, base_y: usize) -> Vec<(usize, usize)> {
    let mut subtrees = vec![];
    for x_offset in 1..trees.width() {
        for y_offset in 0..trees.height() {
            if trees.is_tree(base_x + x_offset, base_y + y_offset) {
                subtrees.push((x_offset, y_offset));
            }
        }
    }
    subtrees
}

pub fn part2(input: &str) -> Result<String, String> {
    let trees = parse(input)?;

    let mut squares = 0;

    for x in 0..trees.width() {
        for y in 0..trees.height() {
            if trees.is_tree(x, y) {
                let subtrees = get_subtrees(&trees, x, y);
                for (x_offset, y_offset) in subtrees {
                    if y_offset > x {
                        // guard against negative overflow
                        continue;
                    }
                    let tree_1 = (x + x_offset - y_offset, y + x_offset + y_offset);
                    let tree_2 = (x - y_offset, y + x_offset);
                    if trees.is_tree(tree_1.0, tree_1.1) && trees.is_tree(tree_2.0, tree_2.1) {
                        squares += 1;
                    }
                }
            }
        }
    }
    Ok(squares.to_string())
}
