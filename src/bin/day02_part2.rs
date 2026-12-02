use aoc_2026::read_chars;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let program = read_chars(file_path).expect("Failed to read program from file");
    println!("Program: {program:?}");
}
