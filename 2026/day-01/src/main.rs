use helpers::*;

use std::collections::HashMap;

mod tests;

aoc_main!();

fn part_1(input: &[String]) -> i64 {
    let ids: Vec<i64> = input.iter().map(|s| s.parse::<i64>().unwrap()).collect();
    let mut occurrences: HashMap<i64, usize> = HashMap::new();

    for id in ids {
        occurrences
            .entry(id)
            .and_modify(|occurrence| *occurrence += 1)
            .or_insert(1);
    }

    let mut common_vec: Vec<(&i64, &usize)> = occurrences.iter().collect();
    common_vec.sort_by(|a, b| b.1.cmp(a.1));

    let mut total: i64 = 1;
    for item in common_vec.iter().take(3) {
        total *= item.0;
    }

    total
}

fn part_2(input: &[String]) -> i64 {
    let ids: Vec<i64> = input.iter().map(|s| s.parse::<i64>().unwrap()).collect();
    let mut occurrences: HashMap<i64, usize> = HashMap::new();

    for id in ids {
        occurrences
            .entry(id)
            .and_modify(|occurrence| *occurrence += 1)
            .or_insert(1);
    }

    let mut common_vec: Vec<(&i64, &usize)> = occurrences.iter().collect();
    common_vec.sort_by(|a, b| a.1.cmp(b.1));

    let mut total: i64 = 1;
    for item in common_vec.iter().take(3) {
        total *= item.0;
    }

    total
}
