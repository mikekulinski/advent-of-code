use std::fs;

fn main() {
    let input = fs::read_to_string("days/day9/inputs/sample.txt").unwrap();
    let parsed = parse_input(input.trim());
    println!("Part 1: {:?}", part_1(&parsed));
    println!("Part 2: {:?}", part_2(&parsed));
}

#[derive(Debug)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeftCorner,
    TopRightCorner,
    BottomLeftCorner,
    BottomRightCorner,
}

#[derive(Debug)]
struct Coords {
    r: i32,
    c: i32,
}

fn parse_input(input: &str) -> Vec<Vec<Tile>> {
    let mut grid = Vec::new();
    for line in input.lines() {
        let mut row = Vec::new();
        for c in line.chars() {
            match c {
                '#' => row.push(Tile::Obstruction),
                '.' => row.push(Tile::Damaged),
                '|' => row.push(Tile::Vertical),
                '-' => row.push(Tile::Horizontal),
                'F' => row.push(Tile::TopLeftCorner),
                '7' => row.push(Tile::TopRightCorner),
                'L' => row.push(Tile::BottomLeftCorner),
                'J' => row.push(Tile::BottomRightCorner),
                _ => panic!("invalid input"),
            }
        }
        grid.push(row);
    }

    grid
}

// This feels like backtracking type problem. First, put together a function that
// provides the possible tiles we can place here. Then try each one and backtrack if one
// doesn't work.
fn part_1(grid: &Vec<Vec<Tile>>) -> i64 {
    print!("{:?}", grid);

    0
}

fn tiles_that_fit(grid: &Vec<Vec<Tile>>, coords: &Coords) -> Vec<Tile> {
    let tiles = Vec::new();

    // Check left.
    let left = Coords {
        r: coords.r,
        c: coords.c - 1,
    };
    if in_bounds(grid, &left) {
        match grid[left.r as usize][left.c as usize] {
            _ => {}
        }
    }

    // Check right.
    let right = Coords {
        r: coords.r,
        c: coords.c + 1,
    };
    if in_bounds(grid, &right) {
        match grid[right.r as usize][right.c as usize] {
            _ => {}
        }
    }

    for (r, c) in vec![(0, 1), (1, 0), (-1, 0), (0, -1)] {
        if let Some(new_r) = coords.r.checked_add(r) {
        } else {
            continue;
        };
        if let Some(new_c) = coords.c.checked_add(c) {
        } else {
            continue;
        };

        // Check what's there to see what
    }

    tiles
}

fn in_bounds(grid: &Vec<Vec<Tile>>, coords: &Coords) -> bool {
    false
}

fn part_2(grid: &Vec<Vec<Tile>>) -> i64 {
    0
}
