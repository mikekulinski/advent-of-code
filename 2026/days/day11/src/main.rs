use std::fs;

fn main() {
    let input = fs::read_to_string("days/day11/inputs/input.txt").unwrap();
    let parsed = parse_input(input.trim());
    println!("Part 1: {:?}", part_1(&parsed));
    println!("Part 2: {:?}", part_2(&parsed));
}

fn parse_input(input: &str) -> Vec<String> {
    input.lines().map(|line| line.to_string()).collect()
}

fn part_1(input: &Vec<String>) -> i64 {
    0
}

fn part_2(input: &Vec<String>) -> i64 {
    0
}
