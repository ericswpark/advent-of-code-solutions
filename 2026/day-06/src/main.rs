use std::collections::{HashMap, HashSet};

use helpers::*;

mod tests;

aoc_main!();

fn part_1(input: &[String]) -> i64 {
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
            .or_insert(HashSet::new())
            .extend(&other_lights);
        other_lights.iter().for_each(|&ol| {
            lights
                .entry(ol)
                .or_insert(HashSet::new())
                .insert(source_light);
        });
    }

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

fn part_2(input: &[String]) -> i64 {
    todo!()
}
