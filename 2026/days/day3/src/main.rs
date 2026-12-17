use std::cmp::{max, Ordering, min};
use std::fs;

fn main() {
    let input = fs::read_to_string("days/day3/inputs/input.txt").unwrap();
    let grid = parse_input(&input);
    println!("Part 1: {}", part_1(&grid));
    println!("Part 2: {}", part_2(&grid));
}

fn parse_input(input: &str) -> Vec<Vec<Item>> {
    let mut grid = Vec::new();
    for line in input.lines() {
        let mut row = Vec::new();
        for c in line.chars() {
            match c {
                '.' => row.push(Item::Ground),
                '#' => row.push(Item::Tree),
                _ => unreachable!("invalid item")
            }
        }
        grid.push(row);
    }

    grid
}

#[derive(Debug)]
enum Item {
    Ground,
    Tree
}

// Find the number of squares of trees found in this map.
// Potential approaches:
// - Enumerate all possible squares, check if they all have a tree. Increment if they do
// - Similar to above, but only check squares if the top left is a tree. Then iterate though squares that fit in the grid.
fn part_1(grid: &Vec<Vec<Item>>) -> i32 {
    let mut num_squares = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, item) in row.iter().enumerate() {
            match item {
                Item::Tree => num_squares += num_squares_from_tree(grid, r, c),
                Item::Ground => continue
            }
        }
    }
    num_squares
}

fn num_squares_from_tree(grid: &Vec<Vec<Item>>, r: usize, c: usize) -> i32 {
    let max_right = grid.first().unwrap().len() - c - 1;
    let max_down = grid.len() - r - 1;
    let max_square_size = min(max_right, max_down);

    // Check all squares of side length 1 up until the max until we run out of space in the grid.
    let mut num_squares = 0;
    for length in 1..=max_square_size {
        // Are there trees on all 4 corners of this square?
        let coords = [(r,c), (r, c+length), (r+length, c), (r+length, c+length)];
        if all_trees(grid, &coords) {
            num_squares += 1;
        }
    }
    num_squares
}

fn all_trees(grid: &Vec<Vec<Item>>, coords: &[(usize, usize); 4]) -> bool {
    for coord in coords {
        if let Item::Ground = &grid[coord.0][coord.1] {
            return false
        }
    }
    true
}

fn part_2(grid: &Vec<Vec<Item>>) -> i32 {
    let mut num_squares = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, item) in row.iter().enumerate() {
            match item {
                Item::Tree => num_squares += num_squares_from_tree_with_rotation(grid, r, c),
                Item::Ground => continue
            }
        }
    }
    num_squares
}

fn num_squares_from_tree_with_rotation(grid: &Vec<Vec<Item>>, r: usize, c: usize) -> i32 {
    // Check all squares of side length 1 up until the max until we run out of space in the grid.
    let mut num_squares = 0;
    let mut length = 1;
    loop {
        let all_squares = all_squares((r as i32, c as i32), length);
        let valid_squares = filter_out_of_bounds(grid, &all_squares);
        if valid_squares.len() == 0 {
            return num_squares
        }

        for square in valid_squares {
            // Are there trees on all 4 corners of this square?
            let square = square.map(|v| (v.0 as usize, v.1 as usize));
            if all_trees(grid, &square) {
                num_squares += 1;
            }
        }
        length+=1
    }
}

fn all_squares(coords: (i32, i32), length: i32) -> Vec<[(i32, i32); 4]> {
    let (r, c) = coords;
    // For each possible rotation, list out all 4 vertices of the square.
    // There are length possible rotations before repeating the same shape.
    let mut squares = vec![];
    for rot in 0..length {
        let sq = [
            (r,c),
            (r+rot, c+length-rot),
            (r+length-rot, c-rot),
            (r+length, c+length-2*rot)]; // Vertex should be defined as v3 = v1 + v2 - v0, and then simplified.
        squares.push(sq);
    }
    squares
}

fn filter_out_of_bounds(grid: &Vec<Vec<Item>>, squares: &Vec<[(i32, i32); 4]>) -> Vec<[(i32, i32); 4]> {
    let mut filtered_squares = vec![];
    for square in squares {
        let mut valid = true;
        for v in square.iter() {
            // If any vertex is out of bounds, mark as invalid and stop.
            if v.0 < 0 || v.0 >= grid.len() as i32
                || v.1 < 0 || v.1 >= grid.first().unwrap().len() as i32 {
                valid = false;
                break;
            }
        }
        if valid {
            filtered_squares.push(*square);
        }
    }

    filtered_squares
}