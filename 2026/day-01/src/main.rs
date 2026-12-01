use helpers::*;

use std::{cmp::Reverse, collections::HashMap};

mod tests;

aoc_main!();

fn part_1(input: &[String]) -> i64 {
    let occurrences = get_occurrences(input);
    let mut common_vec: Vec<(&i64, &usize)> = occurrences.iter().collect();
    common_vec.sort_unstable_by_key(|a| Reverse(a.1));
    common_vec.iter().take(3).fold(1, |acc, e| acc * e.0)
}

fn part_2(input: &[String]) -> i64 {
    let occurrences = get_occurrences(input);
    let mut common_vec: Vec<(&i64, &usize)> = occurrences.iter().collect();
    common_vec.sort_unstable_by_key(|a| a.1);
    common_vec.iter().take(3).fold(1, |acc, e| acc * e.0)
}

fn get_occurrences(input: &[String]) -> HashMap<i64, usize> {
    let ids: Vec<i64> = input.iter().map(|s| s.parse::<i64>().unwrap()).collect();
    let mut occurrences: HashMap<i64, usize> = HashMap::new();

    for id in ids {
        occurrences
            .entry(id)
            .and_modify(|occurrence| *occurrence += 1)
            .or_insert(1);
    }

    occurrences
}
