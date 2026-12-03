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
            println!("Step 0 top-left corner of square at ({top_left_row}, {top_left_col})");
            let max_right = grid.num_columns() - top_left_col;
            let max_down = grid.num_rows() - top_left_row;
            for right_try in 1..max_right {
                for down_try in 0..max_down {
                    if down_try > top_left_col {
                        continue;
                    }

                    let top_right_row = top_left_row + down_try;
                    let top_right_col = top_left_col + right_try;
                    if grid.get(top_right_row, top_right_col) != Some(&'#') {
                        continue;
                    }
                    println!("Step 1 top-right corner at ({top_right_row}, {top_right_col})");

                    let bottom_left_row = top_left_row + right_try;
                    let bottom_left_col = top_left_col - down_try;
                    if grid.get(bottom_left_row, bottom_left_col) != Some(&'#') {
                        continue;
                    }
                    println!("Step 2 bottom-left corner at ({bottom_left_row}, {bottom_left_col})");

                    let bottom_right_row = bottom_left_row + down_try;
                    let bottom_right_col = bottom_left_col + right_try;
                    if grid.get(bottom_right_row, bottom_right_col) != Some(&'#') {
                        continue;
                    }
                    println!("Step 3 bottom-right corner at ({bottom_right_row}, {bottom_right_col})");

                    squares_found += 1;
                }
            }
        }
    }
    println!("Total squares found: {squares_found}");
}
