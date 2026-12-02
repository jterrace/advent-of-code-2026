use std::env;
use std::error;
use std::fs;

fn read_chars(path: &str) -> Result<Vec<char>, Box<dyn error::Error>> {
    let contents = fs::read_to_string(path)?;
    let chars = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .flat_map(|line| line.trim().chars())
        .collect::<Vec<char>>();
    Ok(chars)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let program = read_chars(file_path).expect("Failed to read program from file");
    println!("Program: {program:?}");

    let mut waypoints = "roygbv".chars().cycle().enumerate().skip(1).peekable();
    for &char in program.iter() {
      println!("Finding next {char}");
      waypoints.find(|&(_, c)| c == char);
      println!("Next waypoint: {:?}", waypoints.peek());
    }

    println!("Distance traveled: {}", waypoints.peek().unwrap().0 - 1);
}
