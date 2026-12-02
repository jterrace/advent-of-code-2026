use aoc_2026::read_chars;
use std::env;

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
