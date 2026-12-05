use aoc_2026::read_lines;
use itertools::Itertools;
use std::collections::HashSet;
use std::env;
use std::fmt::Debug;

trait MicrowaveButton: Debug {
    fn press(&self, current: u64) -> u64;
}

#[derive(Debug)]
struct AppendButton {
    suffix: u64,
}
impl MicrowaveButton for AppendButton {
    fn press(&self, current: u64) -> u64 {
        current * 10 + self.suffix
    }
}

#[derive(Debug)]
struct MultiplyButton {
    multiplier: u64,
}
impl MicrowaveButton for MultiplyButton {
    fn press(&self, current: u64) -> u64 {
        current * self.multiplier
    }
}

#[derive(Debug)]
struct DivideButton {
    divisor: u64,
}
impl MicrowaveButton for DivideButton {
    fn press(&self, current: u64) -> u64 {
        current / self.divisor
    }
}

#[derive(Debug)]
struct ReplaceButton {
    from: char,
    to: char,
}
impl MicrowaveButton for ReplaceButton {
    fn press(&self, current: u64) -> u64 {
        current
            .to_string()
            .chars()
            .map(|c| if c == self.from { self.to } else { c })
            .collect::<String>()
            .parse::<u64>()
            .unwrap_or(0)
    }
}

#[derive(Debug)]
struct OctalButton;
impl MicrowaveButton for OctalButton {
    fn press(&self, current: u64) -> u64 {
        let octal_str = format!("{:o}", current);
        octal_str.parse::<u64>().unwrap_or(0)
    }
}

#[derive(Debug)]
struct BackspaceButton;
impl MicrowaveButton for BackspaceButton {
    fn press(&self, current: u64) -> u64 {
        current / 10
    }
}

fn parse_pieces(buttons_line: &str) -> Vec<Box<dyn MicrowaveButton>> {
    let mut buttons: Vec<Box<dyn MicrowaveButton>> = Vec::new();
    for piece in buttons_line.split_ascii_whitespace() {
        let piece = piece.strip_circumfix("[", "]").unwrap();
        if piece == "bksp" {
            buttons.push(Box::new(BackspaceButton));
        } else if piece == "oct" {
            buttons.push(Box::new(OctalButton));
        } else if let Some(div) = piece.strip_prefix("/") {
            let divisor: u64 = div.parse().unwrap();
            buttons.push(Box::new(DivideButton { divisor: divisor }));
        } else if let Some(mult) = piece.strip_prefix("*") {
            let multiplier: u64 = mult.parse().unwrap();
            buttons.push(Box::new(MultiplyButton {
                multiplier: multiplier,
            }));
        } else if let Some((from_str, to_str)) = piece.split_once("->") {
            assert_eq!(from_str.len(), 1);
            assert_eq!(to_str.len(), 1);
            buttons.push(Box::new(ReplaceButton {
                from: from_str.chars().next().unwrap(),
                to: to_str.chars().next().unwrap(),
            }));
        } else {
            let suffix: u64 = piece.parse().unwrap();
            buttons.push(Box::new(AppendButton { suffix: suffix }));
        }
    }
    buttons
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let lines = read_lines(file_path).expect("Failed to read lines from file");
    assert_eq!(lines.len(), 1, "Expected single line");
    let buttons_line = &lines[0];
    println!("Buttons line: {buttons_line}");
    let buttons = parse_pieces(buttons_line);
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

    let bksp = BackspaceButton;
    assert_eq!(bksp.press(1234), 123);
    assert_eq!(bksp.press(0), 0);
    assert_eq!(bksp.press(1), 0);
    assert_eq!(bksp.press(1299), 129);

    let oct = OctalButton;
    assert_eq!(oct.press(123), 173);
    assert_eq!(oct.press(173), 255);

    let rep = ReplaceButton { from: '0', to: '8' };
    assert_eq!(rep.press(101), 181);
    assert_eq!(rep.press(0), 8);

    let div = DivideButton { divisor: 7 };
    assert_eq!(div.press(118), 16);
    assert_eq!(div.press(16), 2);

    let mult = MultiplyButton { multiplier: 11 };
    assert_eq!(mult.press(0), 0);
    assert_eq!(mult.press(123), 1353);

    let append = AppendButton { suffix: 3 };
    assert_eq!(append.press(0), 3);
    assert_eq!(append.press(3), 33);
}
