use aoc_2026::{print_grid, read_grid};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let grid = read_grid(file_path).expect("Failed to read grid from file");
    print_grid(&grid);

    let mut squares_found = 0;
    for top_left_row in 0..grid.num_rows() {
        for top_left_col in 0..grid.num_columns() {
            if grid[(top_left_row, top_left_col)] != '#' {
                continue;
            }
            for top_right_col in (top_left_col + 1)..grid.num_columns() {
                if grid[(top_left_row, top_right_col)] != '#' {
                    continue;
                }
                let square_width = top_right_col - top_left_col + 1;
                let bottom_left_row = top_left_row + square_width - 1;
                if grid.get(bottom_left_row, top_left_col) != Some(&'#') {
                    continue;
                }
                if grid.get(bottom_left_row, top_right_col) != Some(&'#') {
                    continue;
                }
                println!(
                    "Found square: top-left ({top_left_row}, {top_left_col}), \
                     top-right ({top_left_row}, {top_right_col}), width {square_width}"
                );
                squares_found += 1;
            }
        }
    }
    println!("Total squares found: {squares_found}");
}
