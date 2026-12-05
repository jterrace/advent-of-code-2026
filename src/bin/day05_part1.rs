use aoc_2026::microwave;
use aoc_2026::microwave::MicrowaveButton;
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

    let mut found = HashSet::new();
    for button_presses in 1..=3 {
        for combo in std::iter::repeat_n(buttons.iter(), button_presses).multi_cartesian_product() {
            let mut cur: u64 = 0;
            for button in combo.iter() {
                cur = button.press(cur);
            }
            if found.insert(cur) {
                println!("Found {cur}");
                dbg!(&combo);
            }
        }
    }
    let mut sorted: Vec<_> = found.iter().collect();
    sorted.sort();
    dbg!(sorted);

    let sum: u64 = found.iter().sum();
    println!("sum of found: {sum}");

    let bksp = microwave::BackspaceButton;
    assert_eq!(bksp.press(1234), 123);
    assert_eq!(bksp.press(0), 0);
    assert_eq!(bksp.press(1), 0);
    assert_eq!(bksp.press(1299), 129);

    let oct = microwave::OctalButton;
    assert_eq!(oct.press(123), 173);
    assert_eq!(oct.press(173), 255);

    let rep = microwave::ReplaceButton { from: '0', to: '8' };
    assert_eq!(rep.press(101), 181);
    assert_eq!(rep.press(0), 8);

    let div = microwave::DivideButton { divisor: 7 };
    assert_eq!(div.press(118), 16);
    assert_eq!(div.press(16), 2);

    let mult = microwave::MultiplyButton { multiplier: 11 };
    assert_eq!(mult.press(0), 0);
    assert_eq!(mult.press(123), 1353);

    let append = microwave::AppendButton { suffix: 3 };
    assert_eq!(append.press(0), 3);
    assert_eq!(append.press(3), 33);
}
