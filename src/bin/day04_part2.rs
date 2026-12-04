use aoc_2026::read_lines;
use std::collections::HashSet;
use std::env;
use itertools::Itertools;

fn try_instruction_length(target: &str, instruction_length: usize) -> bool {
    let mut instr_candidates: Vec<HashSet<char>> = Vec::new();
    const COLORS: &str = "roygbv";
    for _ in 0..instruction_length {
        instr_candidates.push(COLORS.chars().collect());
    }
    
    for chunk in &target.chars().chunks(instruction_length) {
      for (program_idx, target_char) in chunk.enumerate() {
        if target_char == '?' {
          continue;
        }
        instr_candidates[program_idx].retain(|&c| c == target_char);
        if instr_candidates[program_idx].is_empty() {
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
