use std::error;
use std::fs;

pub fn read_chars(path: &str) -> Result<Vec<char>, Box<dyn error::Error>> {
    let contents = fs::read_to_string(path)?;
    let chars = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .flat_map(|line| line.trim().chars())
        .collect::<Vec<char>>();
    Ok(chars)
}
