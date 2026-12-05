use std::io::{self, Read};
use std::collections::{HashSet, VecDeque};

#[derive(Debug)]
enum Button {
    Append(usize),
    Mult(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp
}

#[derive(Debug)]
struct ParseButtonsError;

fn read_buttons() -> Result<Vec<Button>, ParseButtonsError> {
    fn parse_num(num_str: &str) -> Result<usize, ParseButtonsError> {
        num_str.parse().map_err(|_| ParseButtonsError)
    }

    fn str_to_button(string: &str) -> Result<Button, ParseButtonsError> {
        let trimmed = string.strip_prefix('[')
            .and_then(|string| string.strip_suffix(']'))
            .ok_or_else(|| ParseButtonsError)?;

        if trimmed == "oct" {
            Ok(Button::Oct)
        } else if trimmed == "bksp" {
            Ok(Button::Bksp)
        } else if let Some(num) = trimmed.strip_prefix('*') {
            let value = parse_num(num)?;
            Ok(Button::Mult(value))
        } else if let Some(num) = trimmed.strip_prefix('/') {
            let value = parse_num(num)?;
            Ok(Button::Div(value))
        } else if let Some((num1, num2)) = trimmed.split_once("->") {
            let (value1, value2) = (parse_num(num1)?, parse_num(num2)?);
            Ok(Button::Replace(value1, value2))
        } else {
            let value = parse_num(trimmed)?;
            Ok(Button::Append(value))
        }
    }

    let stdin = io::stdin();

    let mut input = String::new();
    stdin.lock().read_to_string(&mut input).map_err(|_| ParseButtonsError)?;

    input.split_ascii_whitespace()
        .map(str_to_button)
        .collect()
}

fn apply_button(num: usize, button: &Button) -> usize {
    fn replace_digit(mut num: usize, orig: usize, new: usize) -> usize {
        if num == orig {
            return new;
        }

        let (mut res, mut base) = (0, 1);

        while num > 0 {
            let mut digit = num % 10;
            if digit == orig { digit = new; }

            res += digit * base;
            base *= 10;
            num /= 10;
        }

        res
    }

    fn to_oct(mut num: usize) -> usize {
        let (mut res, mut base) = (0, 1);

        while num > 0 {
            res += base * (num & 0x7);
            base *= 10;
            num >>= 3;
        }

        res
    }

    let new_num = match button {
        Button::Append(digit) => num * 10 + digit,
        Button::Mult(fact) => num * fact,
        Button::Div(quot) => num / quot,
        Button::Replace(orig, new) => replace_digit(num, *orig, *new),
        Button::Oct => to_oct(num),
        Button::Bksp => num / 10
    };

    if new_num <= 9999 { new_num } else { num }
}

fn sum_of_reachable_numbers(buttons: &[Button], depth: usize) -> usize {
    let mut nums = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);

    for _ in 0..depth {
        if queue.is_empty() {
            break;
        }

        for _ in 0..queue.len() {
            let num = queue.pop_front().unwrap();

            for button in buttons {
                let new_num = apply_button(num, button);
                
                if nums.insert(new_num) {
                    queue.push_back(new_num);
                }
            }
        }
    }

    nums.into_iter().sum()
}

fn main() {
    let buttons = read_buttons().expect("Could not read buttons from input");

    let result1 = sum_of_reachable_numbers(&buttons, 3);
    println!("{result1}");

    // We use a depth of 10000 since there are 10000 possible numbers in total
    // and at least one number is generated per level
    let result2 = sum_of_reachable_numbers(&buttons, 10000);
    println!("{result2}");
}
