use std::collections::HashMap;
use std::env;
use std::error;
use std::fs;

fn read_ints(path: &str) -> Result<Vec<i32>, Box<dyn error::Error>> {
    let contents = fs::read_to_string(path)?;
    let numbers = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().parse::<i32>())
        .collect::<Result<Vec<i32>, _>>()?;
    Ok(numbers)
}

fn frequency_count(nums: &Vec<i32>) -> HashMap<i32, usize> {
    let mut freq = HashMap::new();
    for &num in nums {
        *freq.entry(num).or_insert(0) += 1;
    }
    freq
}

fn sort_by_value(freq: &HashMap<i32, usize>) -> Vec<(&i32, &usize)> {
    let mut count_vec: Vec<(&i32, &usize)> = freq.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));
    count_vec
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let vals = read_ints(file_path).expect("Failed to read integers from file");
    let freq = frequency_count(&vals);
    println!("Frequencies: {freq:?}");

    let by_value = sort_by_value(&freq);

    let a = by_value[0].0;
    let b = by_value[1].0;
    let c = by_value[2].0;
    println!("Top 3 most frequent integers: {a}, {b}, {c}");
    let product = a * b * c;
    println!("Product of top 3 most frequent integers: {product}");

    let z = by_value[by_value.len() - 1].0;
    let y = by_value[by_value.len() - 2].0;
    let x = by_value[by_value.len() - 3].0;
    println!("Bottom 3 least frequent integers: {x}, {y}, {z}");
    println!("Product of bottom 3 least frequent integers: {}", x * y * z);
}
