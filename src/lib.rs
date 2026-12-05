use array2d::Array2D;
use std::error;
use std::fs;

pub mod microwave;

pub fn read_chars(path: &str) -> Result<Vec<char>, Box<dyn error::Error>> {
    let contents = fs::read_to_string(path)?;
    let chars = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .flat_map(|line| line.trim().chars())
        .collect::<Vec<char>>();
    Ok(chars)
}

pub fn read_grid(path: &str) -> Result<Array2D<char>, Box<dyn error::Error>> {
    let contents = fs::read_to_string(path)?;
    let chars = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();
    let array = Array2D::from_rows(&chars).expect("Failed to create Array2D from rows");
    Ok(array)
}

pub fn print_grid(grid: &Array2D<char>) {
    for row_iter in grid.rows_iter() {
        for element in row_iter {
            print!("{}", element);
        }
        println!();
    }
}

pub fn valid_printing(target: &str, instructions: &str) -> bool {
    if instructions.len() > target.len() {
        return false;
    }
    for (target_c, instr_c) in std::iter::zip(target.chars(), instructions.chars().cycle()) {
        if target_c != instr_c && target_c != '?' {
            return false;
        }
    }
    true
}

pub fn is_prefix(target: &str, instructions: &str) -> bool {
    if instructions.len() > target.len() {
        return false;
    }
    for (target_c, instr_c) in std::iter::zip(target.chars(), instructions.chars()) {
        if target_c != instr_c && target_c != '?' {
            return false;
        }
    }
    true
}

pub fn read_lines(path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;
    let lines = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().to_string())
        .collect::<Vec<String>>();
    Ok(lines)
}
