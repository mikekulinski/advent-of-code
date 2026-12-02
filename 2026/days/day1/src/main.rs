use std::collections::HashMap;
use std::fs;
use std::str::FromStr;

fn main() {
    let input = fs::read_to_string("days/day1/inputs/input.txt").unwrap();
    let ids = parse_input(input.trim());
    println!("Part 1: {}", part_1(&ids));
    println!("Part 2: {}", part_2(&ids));
}

// Find the 3 most common IDs in the list.
fn part_1(ids: &Vec<i32>) -> i32 {
    let mut freq = HashMap::<i32, i32>::new();
    for id in ids {
        freq.entry(*id).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut most_common: Vec<(i32, i32)> = freq.iter().map(|(id, freq)| (*id, *freq)).collect();
    // Sort in descending order.
    most_common.sort_by(|(_, freq1), (_, freq2)| freq2.cmp(&freq1));
    // Now just grab the first 3's IDs and multiply together.
    most_common[0..3]
        .iter()
        .map(|(id, _)| *id)
        .reduce(|acc, id| acc * id)
        .unwrap()
}

// Find the 3 least common IDs in the list.
fn part_2(ids: &Vec<i32>) -> i32 {
    let mut freq = HashMap::<i32, i32>::new();
    for id in ids {
        freq.entry(*id).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut most_common: Vec<(i32, i32)> = freq.iter().map(|(id, freq)| (*id, *freq)).collect();
    // Sort in descending order.
    most_common.sort_by(|(_, freq1), (_, freq2)| freq1.cmp(&freq2));
    // Now just grab the first 3's IDs and multiply together.
    most_common[0..3]
        .iter()
        .map(|(id, _)| *id)
        .reduce(|acc, id| acc * id)
        .unwrap()
}

fn parse_input(input: &str) -> Vec<i32> {
    let mut ids = vec![];
    for line in input.lines() {
       ids.push( i32::from_str(line.trim()).unwrap());
    }
    ids
}
