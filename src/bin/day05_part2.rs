use aoc_2026::microwave;
use aoc_2026::read_lines;
use itertools::Itertools;
use std::collections::HashSet;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let lines = read_lines(file_path).expect("Failed to read lines from file");
    assert_eq!(lines.len(), 1, "Expected single line");
    let buttons_line = &lines[0];
    println!("Buttons line: {buttons_line}");
    let buttons = microwave::parse_pieces(buttons_line);
    println!("found {} buttons", buttons.len());
    dbg!(&buttons);

    let mut found: HashSet<u64> = HashSet::new();
    let mut to_visit: HashSet<u64> = HashSet::new();
    to_visit.insert(0);
    while !to_visit.is_empty() {
        let cur_number = to_visit.iter().next().unwrap().clone();
        to_visit.remove(&cur_number);
        found.insert(cur_number);
        for button in buttons.iter() {
            let candidate = button.press(cur_number);
            if candidate > 9999 {
                continue;
            }
            if found.contains(&candidate) {
                continue;
            }
            to_visit.insert(candidate);
        }
    }

    let sum: u64 = found.iter().sum();
    println!("sum of found: {sum}");
}
