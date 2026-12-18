use std::cmp::max;
use std::collections::{HashMap, HashSet};
use std::fs;
use regex::Regex;

fn main() {
    let input = fs::read_to_string("days/day7/inputs/input.txt").unwrap();
    let instructions = parse_input(input.trim());
    println!("Part 1: {:?}", part_1(&instructions));
    println!("Part 2: {:?}", part_2(&instructions));
}

#[derive(Debug, Clone)]
struct Coords{x: i32, y: i32}

#[derive(Debug)]
enum Instruction {
    At(String, Coords), // Specifies the exact location of the identifier
    From(String, Coords, String), // Specifies an offset from a given identifier
    Between(String, String, String) // The mid point between 2 identifiers
}

// Parse the input and build a map of ID -> the full Instruction, dependencies, coords, and all.
fn parse_input(input: &str) -> HashMap<String, Instruction> {
    let at_regex = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap(); // Regex for At
    let from_regex = Regex::new(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap(); // Regex for From
    let between_regex = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap(); // Regex for Between

    let mut instructions = HashMap::new();
    for line in input.lines() {
        match line {
            _ if at_regex.is_match(line) => {
                let captures = at_regex.captures(line).unwrap();
                println!("{:?}", captures);
                let id = &captures[1];
                let x: i32 = captures[2].parse().unwrap();
                let y: i32 = captures[3].parse().unwrap();
                let instruction = Instruction::At(id.to_string(), Coords{x, y});
                instructions.insert(id.to_string(), instruction);
            }
            _ if from_regex.is_match(line) => {
                let captures = from_regex.captures(line).unwrap();
                let id1 = &captures[1];
                let x: i32 = captures[2].parse().unwrap();
                let y: i32 = captures[3].parse().unwrap();
                let id2 = &captures[4];
                let instruction = Instruction::From(id1.to_string(), Coords{x, y}, id2.to_string());
                instructions.insert(id1.to_string(), instruction);
            }
            _ if between_regex.is_match(line) => {
                let captures = between_regex.captures(line).unwrap();
                let id1 = &captures[1];
                let id2 = &captures[2];
                let id3 = &captures[3];
                let instruction = Instruction::Between(id1.to_string(), id2.to_string(), id3.to_string());
                instructions.insert(id1.to_string(), instruction);
            }
            _ => panic!("no matching regex")
        }
    }

    instructions
}


// Given a set of instructions, we want to build up a graph of dependencies for which
// we can solve where the SHOVEL is.
// - AT is already satisfied
// - FROM is dependent on the value of the other id it's relative to
// - BETWEEN is dependent on the 2 ids it's dependent on
//
// To start, we can simply iterate through all the instructions and fin
fn part_1(instructions: &HashMap<String,Instruction>) -> Coords {
    println!("{:?}", instructions);
    let adj_list = build_adj_list(instructions);
    println!("{:?}", adj_list);

    let sorted_list = topological_sort(&adj_list, "SHOVEL");
    println!("{:?}", sorted_list);

    // Now that we have a topological sort, go through the instructions in order and calculate their
    // values. We know for sure that once we try to calculate something, it's dependencies must
    // have already been calculated.
    let locations = calculate_locations(&sorted_list, &instructions);

    locations.get("SHOVEL").unwrap().clone()
}

// Create an adjacency list where each id is mapped to what it's dependent on.
fn build_adj_list(instructions: &HashMap<String,Instruction>) -> HashMap<String, Vec<String>> {
    let mut adj_list = HashMap::new();
    for (_, instruction) in instructions  {
        match instruction {
            Instruction::At(id, _) => {
                adj_list.insert(id.to_string(), vec![]);
            },
            Instruction::From(id, _, id2) => {
                adj_list.insert(id.to_string(), vec![id2.to_string()]);
            }
            Instruction::Between(id, id2, id3) => {
                adj_list.insert(id.to_string(), vec![id2.to_string(), id3.to_string()]);
            }
        }
    }

    adj_list
}

// Topologically sorts the adj list so that we only add an id to the list if all its dependencies
// have already been done.
// TODO: Figure out how to do cycle detection.
fn topological_sort(adj_list: &HashMap<String, Vec<String>>, start: &str) -> Vec<String> {
    let mut sorted_list = Vec::new();
    let mut processed = HashSet::new();

    // Start at start since that's what we're searching for, and we don't care if something
    // is dependent on it.
    dfs(adj_list, &mut processed, &mut sorted_list, start.to_string());

    sorted_list
}

fn dfs(
    adj_list: &HashMap<String, Vec<String>>,
    processed: &mut HashSet<String>,
    sorted_list: &mut Vec<String>,
    id: String,
) {
    let deps = adj_list.get(&id).unwrap();
    for dep in deps {
        dfs(adj_list, processed, sorted_list, dep.to_string());
    }

    // We've explored all depedencies, so we must have added them to the sorted list by now.
    // So simplify mark this as processed and add to the sorted list.
    processed.insert(id.to_string());
    sorted_list.push(id.to_string());
}

fn calculate_locations(sorted_list: &Vec<String>, instructions: &HashMap<String,Instruction>) -> HashMap<String, Coords> {
    let mut locations: HashMap<String, Coords> = HashMap::new();

    for id in sorted_list {
        let instruction = instructions.get(id).unwrap();
        match instruction {
            Instruction::At(id, coords) => {
                locations.insert(id.to_string(), coords.clone());
            },
            Instruction::From(id, offset, id2) => {
                let id2_location = locations.get(id2).unwrap();
                let location = Coords{
                    x: id2_location.x + offset.x,
                    y: id2_location.y + offset.y,
                };
                locations.insert(id.to_string(), location);
            }
            Instruction::Between(id, id2, id3) => {
                let id2_location = locations.get(id2).unwrap();
                let id3_location = locations.get(id3).unwrap();
                let location = Coords{
                    x: (id2_location.x + id3_location.x) / 2,
                    y: (id2_location.y + id3_location.y) / 2,
                };
                locations.insert(id.to_string(), location);
            }
        }
    }

    locations
}

fn part_2(instructions: &HashMap<String,Instruction>) -> Coords {
    println!("{:?}", instructions);
    let adj_list = build_adj_list(instructions);
    println!("{:?}", adj_list);

    let sorted_list = topological_sort(&adj_list, "SHOVEL");
    println!("{:?}", sorted_list);

    // Now that we have a topological sort, go through the instructions in order and calculate their
    // values. We know for sure that once we try to calculate something, it's dependencies must
    // have already been calculated.
    let locations = calculate_locations(&sorted_list, &instructions);

    // Now that we have the locations, let's print out them all out so we can visual what they are.
    // Ideally we can find an X in that image.
    print_locations(&locations);

    Coords{x: 0, y: 0}
}

fn print_locations(locations: &HashMap<String, Coords>) {
    // Get the max coords we need for this grid.
    let max_x = locations.values().map(|loc| loc.x).max().unwrap()+1;
    let max_y = locations.values().map(|loc| loc.y).max().unwrap()+1;

    // Now precreate empty strings the size of the max grid size.
    let mut rows = Vec::new();
    for _ in 0..max_y {
        let row = vec![' '; max_x as usize];
        rows.push(row);
    }

    // Now for each location we found, fill the grid.
    for (_, coords) in locations {
        rows[coords.y as usize][coords.x as usize] = '.';
    }

    // Print each line.
    for row in rows {
        println!("{}", row.into_iter().collect::<String>())
    }
}