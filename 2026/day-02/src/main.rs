use std::collections::HashMap;

use helpers::*;

mod tests;

aoc_main!();

fn get_mapping(ch: char) -> i64 {
    match ch {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("bad waypoint or instruction"),
    }
}

fn get_distance(a: char, b: char) -> i64 {
    let d = get_mapping(b) - get_mapping(a);
    if d <= 0 { d + 6 } else { d }
}

fn part_1(input: &[String]) -> i64 {
    let mut current = 'r';
    input[0]
        .chars()
        .map(|instruction| {
            let distance = get_distance(current, instruction);
            current = instruction;
            distance
        })
        .sum()
}

fn part_2(input: &[String]) -> i64 {
    let mut instruction_count: HashMap<char, i64> = HashMap::new();
    input[0].chars().for_each(|i| {
        instruction_count
            .entry(i)
            .and_modify(|c| *c += 1)
            .or_insert(1);
    });

    let mut current = 'r';
    ['r', 'v', 'b', 'g', 'y', 'o']
        .iter()
        .map(|key| {
            let count = *instruction_count.get(key).unwrap_or(&0i64);

            (0..count)
                .map(|_| {
                    let distance = get_distance(current, *key);
                    current = *key;
                    distance
                })
                .sum::<i64>()
        })
        .sum()
}
