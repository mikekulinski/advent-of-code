use std::string::String;
use std::collections::{HashSet, VecDeque};
use std::fs;

fn main() {
    let input = fs::read_to_string("days/day5/inputs/input.txt").unwrap();
    let barcodes = parse_input(input.trim());
    println!("Part 1: {}", part_1(&barcodes));
    println!("Part 2: {}", part_2(&barcodes));
}

#[derive(Eq, Hash, PartialEq, Debug)]
enum Button {
    Number(i32),
    Multiply(i32),
    Divide(i32),
    Replace{from: i32, to:i32},
    Octal,
    Backspace,
}

fn press_button(val: &String, button: &Button) -> String {
    match button {
        Button::Number(digit) => {
            if val == "0" {
                // Special case for 0 where we replace 0 with the number.
                digit.to_string()
            } else {
                // Append that digit to the end of the number.
                val.clone() + digit.to_string().as_str()
            }
        },
        Button::Multiply(multiplier) => {
            // Multiply by that number.
            let val: i32 = val.parse().unwrap();
            (val * multiplier).to_string()
        }
        Button::Divide(divisor) => {
            // Divide by that number.
            let val: i32 = val.parse().unwrap();
            (val / divisor).to_string()
        }
        Button::Replace{from, to} => {
            // Replace all occurrences of from with to.
            val.replace(&from.to_string(), &to.to_string())
        }
        Button::Octal => {
            // Convert the value into its octal form.
            let val: i32 = val.parse().unwrap();
            format!("{val:o}")
        }
        Button::Backspace => {
            // Backspace with a single digit returns to 0.
            if val.chars().count() == 1 {
                return "0".to_string()
            }
            // Otherwise remove the last digit.
            match val.char_indices().next_back() {
                Some((idx, _)) => (&val[..idx]).to_string(),
                None => panic!("should never happen since there should always be at least the digit 0")
            }
        }
    }
}

fn parse_input(input: &str) -> HashSet<Button> {
    let buttons: Vec<&str> = input.split(" ").collect();
    let mut available_buttons = HashSet::new();
    for button in buttons {
        let inner = button.strip_prefix('[').unwrap().strip_suffix(']').unwrap();

        let b = match inner {
            "bksp" => Button::Backspace,
            "oct" => Button::Octal,
            _ if inner.starts_with("*") => {
                let val = inner[1..].parse().unwrap();
                Button::Multiply(val)
            },
            _ if inner.starts_with("/") => {
                let val = inner[1..].parse().unwrap();
                Button::Divide(val)
            },
            _ if inner.contains("->") => {
                let vals: Vec<&str> = inner.split("->").collect();
                let from= vals.first().unwrap().parse().unwrap();
                let to = vals.last().unwrap().parse().unwrap();
                Button::Replace{from, to}
            },
            _ => {
                let val = inner.parse().unwrap();
                Button::Number(val)
            }
        };

        available_buttons.insert(b);
    }

    available_buttons
}

// With up to 3 button presses, figure out all the unique possible outputs you can create
// after applying the operation to the current number.
fn part_1(buttons: &HashSet<Button>) -> i32 {
    println!("{:?}", buttons);
    let mut unique_vals = HashSet::new();
    // For up to 3 button presses, explore all possible end states.
    for num_presses in 0..=3 {
        // Press buttons that many times and add all unique outputs to the set.
        press_some_buttons(buttons, &mut unique_vals, &String::from("0"), num_presses)
    }
    // Now tally up the total value of all those unique values.
    unique_vals.into_iter().sum()
}

fn press_some_buttons(buttons: &HashSet<Button>, unique_vals: &mut HashSet<i32>, current_val: &String, num_presses: i32) {
    // If we don't have any more presses left, then just add that current number to the unique vals.
    if num_presses == 0 {
        unique_vals.insert(current_val.parse().unwrap());
        return
    }

    // Otherwise, try pressing all buttons.
    for button in buttons {
        let new_val = press_button(&current_val, &button);
        // Now recurse having pressed a button.
        press_some_buttons(buttons, unique_vals, &new_val, num_presses-1);
    }
}

fn part_2(buttons: &HashSet<Button>) -> i32 {
    let mut seen = HashSet::new();
    // We have unlimited presses now, but we want to cap out on any operations that would put us above 4 digits.
    // Let's instead use BFS to explore the graph of all reachable solutions from 0.
    // Each node is a number value we're at, and each edge is a button we can press to go to a different node.
    let mut queue = VecDeque::from(vec![String::from("0")]);
    seen.insert(String::from("0").clone());

    while let Some(val) = queue.pop_front() {
        // Try pressing all buttons from this value to transition to a new one.
        for button in buttons {
            let new_val = press_button(&val, &button);
            if seen.contains(&new_val) || new_val.chars().count() > 4 {
                // We've already seen this, or the next value is over 4 digits.
                // So stop exploring further.
                continue
            } else {
                seen.insert(new_val.clone());
                queue.push_back(new_val);
            }
        }
    }

    // Now tally up the total value of all those unique values.
    seen.into_iter().map(|x| x.parse::<i32>().unwrap()).sum()
}