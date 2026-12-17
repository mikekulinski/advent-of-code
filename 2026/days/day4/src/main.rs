use std::cmp::min;
use std::fs;
use clap::Parser;

fn main() {
    let input = fs::read_to_string("days/day4/inputs/input.txt").unwrap();
    let barcodes = parse_input(input.trim());
    println!("Part 1: {}", part_1(&barcodes));
    println!("Part 2: {}", part_2(&barcodes));
}

#[derive(PartialEq, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            '?' => Ok(Color::Any),
            _ => Err(format!("invalid color: {c:?}")),
        }
    }
}

fn parse_input(input: &str) -> Vec<Vec<Color>> {
    let mut barcodes = vec![];
    for line in input.lines() {
        let barcode = line.chars().map(|c| c.try_into().unwrap()).collect();
        barcodes.push(barcode);
    }

    barcodes
}

// Find the minimum number of instructions needed to print out a barcode.
// An instruction consists of a sequence of characters that can be repeated.
fn part_1(barcodes: &Vec<Vec<Color>>) -> usize {
    let mut total_instructions = 0;
    for barcode in barcodes {
        let instructions = min_instructions(&barcode);
        total_instructions += instructions;
    }

    total_instructions
}

fn min_instructions(barcode: &Vec<Color>) -> usize {
    // Start with length 1 and keep increasing the window size until
    // something can be used for the entire barcode. That is the minimum number of
    // instructions, so we can just return that.
    let mut length = 1;
    while length < barcode.len() {
        let prefix = &barcode[0..length];
        if valid_prefix(barcode, prefix.to_vec()) {
            break
        }
        length += 1;
    }

    length
}

// For the given prefix, check if we can tile it until the end.
fn valid_prefix(barcode: &Vec<Color>, mut prefix: Vec<Color>) -> bool {
    for (i, actual_color) in barcode.iter().enumerate() {
        let prefix_i = i % prefix.len();
        let prefix_color = &prefix[prefix_i];
        match (actual_color, prefix_color) {
            (Color::Any, _) => continue, // If the actual color is a ?, then it always matches.
            (_, Color::Any) => {
                // If the prefix has a ?, then set it to the first actual color we have since all
                // the following will need to be the same for it to be a valid prefix.
                prefix[prefix_i] = actual_color.clone();
                continue
            }
            (x, y) => {
                // If they are both actual colors, mark invalid if they don't match.
                if x != y {
                    return false
                }
            }
        }

    }
    true
}

fn part_2(barcodes: &Vec<Vec<Color>>) -> usize {
    let barcode = barcodes.iter().flat_map(|x| x.clone()).collect();
    let instructions = min_instructions(&barcode);
    instructions
}
