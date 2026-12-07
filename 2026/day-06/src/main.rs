use std::collections::{HashMap, HashSet};

use helpers::*;
use pathfinding::directed::dijkstra::dijkstra;
use z3::{Solver, ast::Int};

mod tests;

aoc_main!();

fn part_1(input: &[String]) -> i64 {
    let mut lights: HashMap<i64, HashSet<i64>> = get_light_graph(input);

    while lights.keys().len() > 1 {
        // Find entries that have a connection count < 4 (outer ring)
        let outer_lights: Vec<i64> = lights
            .iter()
            .filter(|&x| x.1.len() < 4)
            .map(|x| *x.0)
            .collect();

        // Remove them all from the lights array
        outer_lights.iter().for_each(|key| {
            // First get the connections to other lights
            let connected_lights = lights.get(key).unwrap().to_owned();

            // Remove the current light from each connected light
            connected_lights.iter().for_each(|cl| {
                lights.get_mut(cl).unwrap().remove(key);
            });

            // Finally remove ourselves
            lights.remove(key);
        });
    }

    let keys: Vec<i64> = lights.into_keys().collect();
    keys[0]
}

fn part_2(input: &[String]) -> String {
    // Hardcoded for actual puzzle, please use `pt2_inner` for sample input
    let known_coordinates: HashMap<i64, (i64, i64)> =
        HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    pt2_inner(input, &known_coordinates, 2026)
}

fn pt2_inner(
    input: &[String],
    known_coordinates: &HashMap<i64, (i64, i64)>,
    target: i64,
) -> String {
    let mut known_coordinates = known_coordinates.to_owned();
    let mut known_lights: HashSet<i64> = HashSet::new();
    known_coordinates.keys().for_each(|&kc| {
        known_lights.insert(kc);
    });

    let lights: HashMap<i64, HashSet<i64>> = get_light_graph(input);

    loop {
        // Is it solvable yet?
        let candidates = get_possible_points(&lights, &known_coordinates, target);
        if candidates.len() == 1 {
            let answer = candidates[0];
            return format!("{},{}", answer.0, answer.1);
        }

        // Find any point that results in one candidate and add it to the known coordinates
        for light in lights.keys() {
            if *light == target {
                continue;
            }

            // Skip if we've seen this light
            if known_lights.contains(light) {
                continue;
            }

            let candidates = get_possible_points(&lights, &known_coordinates, *light);
            if candidates.len() == 1 {
                known_coordinates.insert(*light, candidates[0]);
                known_lights.insert(*light);
                break;
            }
        }
    }
}

fn get_possible_points(
    lights: &HashMap<i64, HashSet<i64>>,
    known_coordinates: &HashMap<i64, (i64, i64)>,
    point: i64,
) -> Vec<(i64, i64)> {
    let x = Int::fresh_const("x");
    let y = Int::fresh_const("y");
    let solver = Solver::new();

    for known_coordinate in known_coordinates {
        let dist = get_distance(lights, *known_coordinate.0, point);
        solver.assert(
            (abs(&(&x - known_coordinate.1.0)) + abs(&(&y - known_coordinate.1.1))).eq(dist),
        );
    }

    solver
        .solutions([x, y], false)
        .map(|s| {
            let parts: Vec<i64> = s.iter().map(Int::as_i64).map(Option::unwrap).collect();
            (parts[0], parts[1])
        })
        .collect()
}

fn abs(x: &Int) -> Int {
    x.ge(0).ite(x, &-x)
}

fn get_light_graph(input: &[String]) -> HashMap<i64, HashSet<i64>> {
    let mut lights: HashMap<i64, HashSet<i64>> = HashMap::new();

    for line in input {
        let parts: Vec<&str> = line.split('-').collect();
        let source_light = parts[0].parse::<i64>().unwrap();
        let other_lights: Vec<i64> = parts[1]
            .split(',')
            .map(|i| i.parse::<i64>().unwrap())
            .collect();

        lights
            .entry(source_light)
            .or_default()
            .extend(&other_lights);
        other_lights.iter().for_each(|&ol| {
            lights
                .entry(ol)
                .or_default()
                .insert(source_light);
        });
    }

    lights
}

fn get_distance(lights: &HashMap<i64, HashSet<i64>>, a: i64, b: i64) -> i64 {
    let path: (Vec<i64>, i64) = dijkstra(
        &a,
        |x| {
            lights
                .get(x)
                .unwrap()
                .iter()
                .map(|&n| (n, 1))
                .collect::<Vec<(i64, i64)>>()
        },
        |x| *x == b,
    )
    .unwrap();

    // Total cost is Manhattan distance
    path.1
}
