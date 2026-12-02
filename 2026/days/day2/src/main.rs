use std::cmp::{max, Ordering};
use std::collections::VecDeque;
use std::fs;

fn main() {
    let input = fs::read_to_string("days/day2/inputs/input.txt").unwrap();
    println!("Part 1: {}", part_1(&input));
    println!("Part 2: {}", part_2(&input));
}

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

// Find the 3 most common IDs in the list.
fn part_1(input: &str) -> i32 {
    let mut counter = 0;
    let mut i = 0;
    for goal in input.chars() {
        loop {
            counter += 1;
            i = (i + 1) % PATTERN.len() ;
            if PATTERN[i] == goal {
                break
            }
        }
    }

    counter
}

// Rearrange the colors in the robot's program so that each color causes the robot to move as far as possible
// Naive attempt is to sort the program by distance after each step and pick the first one
// of the front and advance that many steps.
fn part_2(input: &str) -> i32 {
    // First convert into a char slice.
    let mut program: Vec<char> = input.chars().collect();

    let mut counter = 0;
    let mut i = 0;
    while program.len() > 0 {
        let current = PATTERN[i];
        // Get the index of the instruction that is farthest away from the current position.
        let farthest_index = program
            .iter()
            .enumerate()
            .max_by_key(|(_idx, val)| distance(current, **val))
            .map(|(idx, _val)| idx)
            .unwrap();

        // Then pop off the front and advance that many steps.
        let goal = program.swap_remove(farthest_index);
        loop {
            counter += 1;
            i = (i + 1) % PATTERN.len() ;
            if PATTERN[i] == goal {
                break
            }
        }
    }

    counter
}

fn distance(from: char, to: char) -> usize {
    let from_index = PATTERN.into_iter().position(|x| x == from).unwrap();
    let to_index = PATTERN.into_iter().position(|x| x == to).unwrap();

    match from_index.cmp(&to_index) {
        Ordering::Less => to_index - from_index,
        Ordering::Equal | Ordering::Greater  => (PATTERN.len() - from_index) + to_index,
    }
}

//
// fn distance_to(i: usize, goal: char) -> usize {
//     let current = PATTERN[i];
//     match goal {
//         // If we're going to the same letter, then we'll wrap around the entire pattern again.
//         current => PATTERN.len(),
//         'r' => 0,
//         'o' => 1,
//         'y' => 2,
//         'g' => 3,
//         'b' => 4,
//         'v' => 5,
//         _ => unreachable!("Invalid : {}", goal),
//     }
// }