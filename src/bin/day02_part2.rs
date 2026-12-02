use aoc_2026::read_chars;
use std::collections::HashMap;
use std::env;

fn frequency_count(chars: &Vec<char>) -> HashMap<char, usize> {
    let mut freq = HashMap::new();
    for &c in chars {
        *freq.entry(c).or_insert(0) += 1;
    }
    freq
}

fn char_next_priority() -> HashMap<char, Vec<char>> {
    let mut priority = HashMap::new();
    let waypoints = "roygbv";
    for char in waypoints.chars() {
        let mut reversed = "vbgyor".chars().cycle();
        reversed.find(|&c| c == char);
        let mut priority_list = vec![char];
        priority_list.extend(reversed.take(5));
        priority.insert(char, priority_list);
    }
    priority
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let program = read_chars(file_path).expect("Failed to read program from file");
    println!("Program: {program:?}");

    let mut frequencies = frequency_count(&program);
    println!("Frequencies: {frequencies:?}");

    let char_next_priority = char_next_priority();
    println!("Character Next Priority: {char_next_priority:?}");

    let mut waypoints = "roygbv".chars().cycle().enumerate().peekable();

    let mut current_char = waypoints.next().unwrap().1;
    while !frequencies.is_empty() {
        println!("Current character: {current_char}");
        let mut next_char = None;
        for &candidate in char_next_priority[&current_char].iter() {
            if !frequencies.contains_key(&candidate) {
                continue;
            }
            frequencies.entry(candidate).and_modify(|count| *count -= 1);
            next_char = Some(candidate);
            break;
        }
        println!("Chose next: {next_char:?}");
        frequencies.retain(|_, &mut count| count > 0);
        println!("Frequencies: {frequencies:?}");
        current_char = waypoints.find(|&(_, c)| c == next_char.unwrap()).unwrap().1;
    }
    println!("Distance traveled: {}", waypoints.peek().unwrap().0 - 1);
}
