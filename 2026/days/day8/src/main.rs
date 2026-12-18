extern crate core;

use core::f64::math:;
use std::fs;

fn main() {
    let input = fs::read_to_string("days/day8/inputs/input.txt").unwrap();
    let (seed, start, length) = parse_input(input.trim());
    println!("Part 1: {:?}", part_1(&seed, start, length));
    println!("Part 2: {:?}", part_2(&seed, start, length));
}

fn parse_input(input: &str) -> (String, usize, usize){
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start = lines.next().unwrap().strip_prefix("Password start: ").unwrap().parse().unwrap();
    let length = lines.next().unwrap().strip_prefix("Password length: ").unwrap().parse().unwrap();
    (seed.to_string(), start, length)
}

fn part_1(seed: &str, start: usize, length: usize) -> String {
    let mut s = seed.to_string();
    let mut n = 1;
    // Keep running the algorithm until we have enough data in the string to extract the password.
    while s.len() < start - 1 + length {
        // Grab a substring of length n, starting at index n-1. Then copy those letters in
        // reverse order onto the end of the string.
        let sub_string = &s[n-1..2*n-1];
        let rev_sub_string: String = sub_string.chars().rev().collect();
        s.extend(rev_sub_string.chars());

        n = n+1;
    }

    // Extract the password from our built-up string. Remember start is 1-indexed.
    let password = s[start-1..start-1 + length].to_string();
    password
}

fn part_2(seed: &str, start: usize, length: usize) -> String {
    "".to_string()
}

fn iteration_when_i_computed(seed: &str, i: usize) {
    // The iteration n where we have i letters in the sequence can be described by.
    // i = seed.len() + N(N+1) / 2
    // Rearranged that's:
    // 0 = N^2 + N - 2*(i - seed.len())
    // By solving using the quadratic formula for N, we can figure out what iteration
    // we need to get that letter.
    // (-b +- sqrt(b^2 - 4ac)) / 2a
    let c = - 2 * (i - seed.len());
    let n = (-1.0 + f64::sqrt((1 - (4*c)) as f64)) / 2.0;
    let n = n.ceil() as usize; // Round up
    todo!()
}

