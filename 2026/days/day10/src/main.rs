use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;
use std::hash::Hash;

fn main() {
    let input = fs::read_to_string("days/day10/inputs/input.txt").unwrap();
    let regions = parse_input(input.trim());
    println!("Part 1: {:?}", part_1(&regions));
    println!("Part 2: {:?}", part_2(&regions));
}

#[derive(Debug)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Coords {
    r: i32,
    c: i32,
}

type Grid = Vec<Vec<Tile>>;

// Parse the input into regions, and build an grid of tiles for each region.
fn parse_input(input: &str) -> Vec<Grid> {
    let regions_str = input.split("\n\n");

    let mut regions = Vec::new();
    for r in regions_str {
        let mut region = Vec::new();
        for line in r.lines() {
            let mut row = Vec::new();
            for c in line.chars() {
                let tile = match c {
                    '.' => Tile::Path,
                    '#' => Tile::Crystal,
                    '@' => Tile::Robot,
                    'S' => Tile::Shelter,
                    _ => panic!("invalid input"),
                };
                row.push(tile);
            }
            region.push(row);
        }
        regions.push(region);
    }

    regions
}

fn part_1(regions: &Vec<Grid>) -> i64 {
    // println!("{:?}", regions);
    // Convert each region into an adj list, of Coords to Coords.
    let mut product_of_instructions = 1;
    for grid in regions {
        product_of_instructions *= solve_region(grid);
    }

    product_of_instructions
}

// We need to find the shortest paths from robots to shelters so that
// all robots find all shelters in the shortest total amount of time.
// 1. Run BFS for each robot to each shelter and keep track of how long
//    each of the paths took.
// 2. Figure out the optimal ordering
fn solve_region(grid: &Grid) -> i64 {
    // First build up all the data structures we'll need.
    let (adj_list, robots, shelters) = parse_grid(grid);

    // Keep a matrix of each robot and the distance to each shelter
    // that we can reach from it.
    let mut distance_matrix = HashMap::<Coords, HashMap<Coords, i64>>::new();
    for robot in &robots {
        let distances = bfs(&adj_list, &shelters, &robot);
        distance_matrix.insert(robot.clone(), distances);
    }

    // Now with that matrix, figure out which combination uses the shortest total instructions.
    // TODO: Improve the performance of this if brute force is too slow.
    let robots: Vec<Coords> = robots.into_iter().collect();
    let shelters: Vec<Coords> = shelters.into_iter().collect();
    shortest_instructions(&robots, &shelters, &distance_matrix, &mut vec![])
}

// Parse the grid into an adj_list and sets of where each robot and shelter is.
fn parse_grid(
    grid: &Grid,
) -> (
    HashMap<Coords, HashSet<Coords>>,
    HashSet<Coords>,
    HashSet<Coords>,
) {
    let potential_directions = [
        Coords { r: 0, c: 1 },
        Coords { r: 1, c: 0 },
        Coords { r: 0, c: -1 },
        Coords { r: -1, c: 0 },
    ];
    let mut adj_list = HashMap::new();
    let mut robots = HashSet::new();
    let mut shelters = HashSet::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, tile) in row.iter().enumerate() {
            let coords = Coords {
                r: r as i32,
                c: c as i32,
            };
            // Keep track of the robots and shelters.
            match tile {
                Tile::Robot => {
                    robots.insert(coords.clone());
                }
                Tile::Shelter => {
                    shelters.insert(coords.clone());
                }
                _ => {}
            }

            let entry = adj_list.entry(coords).or_insert(HashSet::new());
            for dir in &potential_directions {
                let new_coords = Coords {
                    r: r as i32 + dir.r,
                    c: c as i32 + dir.c,
                };
                if is_valid(grid, &new_coords) {
                    // Add to the adj_list for this (r,c)
                    entry.insert(new_coords.clone());
                }
            }
        }
    }

    (adj_list, robots, shelters)
}

fn is_valid(grid: &Grid, coords: &Coords) -> bool {
    if coords.r < 0 || coords.r >= grid.len() as i32 {
        return false;
    }
    if coords.c < 0 || coords.c >= grid.first().unwrap().len() as i32 {
        return false;
    }

    let tile = &grid[coords.r as usize][coords.c as usize];
    match tile {
        // Can't move to Crystals, but all other tiles are ok for now.
        // TODO: Figure out how to deal with other robots sharing the same space.
        Tile::Crystal => false,
        _ => true,
    }
}

fn bfs(
    adj_list: &HashMap<Coords, HashSet<Coords>>,
    shelters: &HashSet<Coords>,
    start: &Coords,
) -> HashMap<Coords, i64> {
    let mut current_gen = Vec::new();
    let mut distance = 0;
    let mut seen = HashSet::new();
    let mut distances = HashMap::new();

    // Process the start first.
    current_gen.push(start);
    seen.insert(start);

    // Go through generation by generation to
    while !current_gen.is_empty() {
        let mut next_gen = Vec::new();
        while let Some(node) = current_gen.pop() {
            // If this is a shelter, mark how far we've traveled. Keep searching its neighbors
            // though since we can technically go through a shelter to get to another tile.
            if shelters.contains(node) {
                distances.insert(node.clone(), distance);
            }

            for neighbor in adj_list.get(node).unwrap() {
                // We've already seen this coordinate, so just skip.
                if seen.contains(neighbor) {
                    continue;
                }

                // Otherwise, add to the next gen so that we explore it.
                next_gen.push(neighbor);
                seen.insert(neighbor);
            }
        }

        // We've explored all nodes at this distance, so set that as the new
        // generation and increase our distance.
        current_gen = next_gen;
        distance += 1;
    }

    distances
}

fn shortest_instructions(
    robots: &[Coords],
    shelters: &Vec<Coords>,
    distance_matrix: &HashMap<Coords, HashMap<Coords, i64>>,
    distances: &mut Vec<(Coords, Coords, i64)>,
) -> i64 {
    // If all robots have a shelter, then return the sum of the distances.
    if robots.is_empty() {
        return distances.iter().map(|(_, _, d)| d).sum();
    }

    // Otherwise, match the next robot to the next available shelter.
    let (robot, new_robots) = robots.split_first().unwrap();
    let available_shelters = distance_matrix.get(robot).unwrap();

    let mut min_distance = i64::MAX;
    for (shelter, distance) in available_shelters {
        // If that shelter has already been picked, then skip it.
        if distances.iter().any(|(_, s, _)| shelter == s) {
            continue;
        }

        let mut new_distances = distances.clone();
        new_distances.push((robot.clone(), shelter.clone(), *distance));

        let num_instructions =
            shortest_instructions(new_robots, shelters, distance_matrix, &mut new_distances);
        if num_instructions < min_distance {
            min_distance = num_instructions;
        }
    }

    min_distance
}

fn part_2(regions: &Vec<Grid>) -> i64 {
    0
}
