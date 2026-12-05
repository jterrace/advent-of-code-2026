use std::fmt::Debug;

pub trait MicrowaveButton: Debug {
    fn press(&self, current: u64) -> u64;
}

#[derive(Debug)]
pub struct AppendButton {
    pub suffix: u64,
}
impl MicrowaveButton for AppendButton {
    fn press(&self, current: u64) -> u64 {
        current * 10 + self.suffix
    }
}

#[derive(Debug)]
pub struct MultiplyButton {
    pub multiplier: u64,
}
impl MicrowaveButton for MultiplyButton {
    fn press(&self, current: u64) -> u64 {
        current * self.multiplier
    }
}

#[derive(Debug)]
pub struct DivideButton {
    pub divisor: u64,
}
impl MicrowaveButton for DivideButton {
    fn press(&self, current: u64) -> u64 {
        current / self.divisor
    }
}

#[derive(Debug)]
pub struct ReplaceButton {
    pub from: char,
    pub to: char,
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
pub struct OctalButton;
impl MicrowaveButton for OctalButton {
    fn press(&self, current: u64) -> u64 {
        let octal_str = format!("{:o}", current);
        octal_str.parse::<u64>().unwrap_or(0)
    }
}

#[derive(Debug)]
pub struct BackspaceButton;
impl MicrowaveButton for BackspaceButton {
    fn press(&self, current: u64) -> u64 {
        current / 10
    }
}

pub fn parse_pieces(buttons_line: &str) -> Vec<Box<dyn MicrowaveButton>> {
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
