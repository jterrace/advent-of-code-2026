use aoc_2026::{is_prefix, read_lines, valid_printing};
use std::env;

fn min_instructions_depth(target: &str, max_depth: usize) -> usize {
    println!("Working on target: {target} at depth {max_depth}");
    const COLORS: &str = "roygbv";
    let mut candidates: Vec<String> = Vec::new();
    candidates.push("".into());
    let mut min_length = usize::MAX;
    while !candidates.is_empty() {
        let instr = candidates.pop().unwrap();
        if instr.len() >= min_length {
            continue;
        }
        if !instr.is_empty() && valid_printing(target, &instr) {
            println!("Found valid instructions: {instr}");
            min_length = min_length.min(instr.len());
        }
        if instr.len() >= target.len() {
            continue;
        }
        let next_color = target.chars().nth(instr.len()).unwrap();
        if next_color != '?' {
            let candidate = format!("{instr}{next_color}");
            if candidate.len() <= min_length
                && candidate.len() <= max_depth
                && is_prefix(target, &candidate)
            {
                candidates.push(candidate);
            }
            continue;
        }
        for var_color in COLORS.chars() {
            let candidate = format!("{instr}{var_color}");
            if candidate.len() <= min_length
                && candidate.len() <= max_depth
                && is_prefix(target, &candidate)
            {
                candidates.push(candidate);
            }
        }
    }
    min_length
}

fn min_instructions(target: &str) -> usize {
    for depth in 1..=target.len() {
        let min_depth = min_instructions_depth(target, depth);
        if min_depth != usize::MAX {
            return min_depth;
        }
    }
    usize::MAX
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let lines = read_lines(file_path).expect("Failed to read lines from file");
    dbg!(&lines);

    let mut total = 0;
    for line in &lines {
        let min_instr = min_instructions(line);
        println!("Line: {line}, min instructions: {min_instr}");
        total += min_instr;
    }
    println!("Total min instructions: {total}");

    let combined_lines = lines.join("");
    // can only get to depth 19 before slowing down too much on full input
    let min_total = min_instructions(&combined_lines);
    println!("min instructions combined: {min_total}");
}
