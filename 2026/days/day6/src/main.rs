use std::collections::{HashMap, HashSet};
use std::fs;

fn main() {
    let input = fs::read_to_string("days/day6/inputs/input.txt").unwrap();
    let grid = parse_input(input.trim());
    println!("Part 1: {}", part_1(&grid));
    println!("Part 2: {}", part_2(&grid));
}

fn parse_input(input: &str) -> HashMap<i32, HashSet<i32>> {
    let mut grid: HashMap<i32, HashSet<i32>> = HashMap::new();
    for line in input.lines() {
        let mut split = line.split("-");
        let light: i32 = split.next().unwrap().parse().unwrap();

        // Add the connected lights to the map for this light.
        let connected_lights = split
            .next()
            .unwrap()
            .split(',')
            .map(|x| x.parse().unwrap())
            .collect::<HashSet<i32>>();

        grid.entry(light).or_default().extend(&connected_lights);

        // For each light, also add a back edge since the wires are bidirectional.
        for connected in connected_lights {
            grid.entry(connected).or_default().insert(light);
        }
    }

    grid
}

// Given aa grid of lights to which ones it's wired up to, which one is in the exact middle?
// My idea is to keep reducing the grid down by removing the lights on the outside that have
// less than 4 wires connected to it.
fn part_1(grid: &HashMap<i32, HashSet<i32>>) -> i32 {
    let mut grid = grid.clone();

    while grid.len() > 1 {
        // First do a pass to find all the lights that have less than 4 wires.
        let lights_to_remove: Vec<i32> = grid.iter().filter_map(|(light, connected)| {
            if connected.len() < 4 {
                Some(*light)
            } else {
                None
            }
        }).collect();

        // Then remove all those from the grid.
        for light in lights_to_remove {
            let connected = grid.remove(&light).unwrap();
            for connected_light in connected {
                let c = grid.get_mut(&connected_light).unwrap();
                c.remove(&light);
            }
        }
    }

    // Get the last item from the grid.
    let (center_light, _) = grid.iter().next().unwrap();
    *center_light
}

fn part_2(grid: &HashMap<i32, HashSet<i32>>) -> i32 {
    0
}
