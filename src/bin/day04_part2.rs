use aoc_2026::read_lines;
use itertools::Itertools;
use std::env;

fn try_instruction_length(target: &str, instruction_length: usize) -> bool {
    let mut instr_candidates = vec!['?'; instruction_length];

    for chunk in &target.chars().chunks(instruction_length) {
        for (program_idx, target_char) in chunk.enumerate() {
            if target_char == '?' {
                continue;
            }
            if instr_candidates[program_idx] == '?' {
                instr_candidates[program_idx] = target_char;
            } else if instr_candidates[program_idx] != target_char {
                return false;
            }
        }
    }

    true
}

fn min_instructions(target: &str) -> usize {
    for depth in 1..=target.len() {
        if try_instruction_length(target, depth) {
            return depth;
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
    let min_total = min_instructions(&combined_lines);
    println!("min instructions combined: {min_total}");
}
