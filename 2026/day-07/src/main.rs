use std::{fmt::Display, ops::Add};

use bimap::BiMap;

use helpers::*;
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Coordinate {
    x: i64,
    y: i64,
}

impl Add for Coordinate {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Coordinate {
    fn between(a: Self, b: Self) -> Self {
        let sum = a + b;
        Self {
            x: sum.x / 2,
            y: sum.y / 2,
        }
    }
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    At(String, Coordinate),
    From(String, Coordinate, String), // X delta away from Y
    Between(String, String, String),  // X is between Y and Z
}

aoc_main!();

fn part_1(input: &[String]) -> String {
    let instructions = get_instructions(input);

    let map = construct_map(&instructions);

    let shovel_coordinate = map.get_by_right("SHOVEL").unwrap();

    shovel_coordinate.to_string()
}

fn part_2(input: &[String]) -> String {
    todo!();
}

fn parse_line(s: &str) -> Instruction {
    let parts: Vec<&str> = s.split(' ').collect();
    let target = parts.first().unwrap();

    if s.contains("is at") {
        let raw_coordinates = parts[3];
        if let Some((x, y)) = raw_coordinates.split_once(',') {
            return Instruction::At(
                target.to_string(),
                Coordinate {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                },
            );
        } else {
            panic!("Bad coordinates for At instruction");
        }
    }

    if s.contains("from") {
        let raw_coordinates = parts[2];
        if let Some((x, y)) = raw_coordinates.split_once(',') {
            let delta_from = parts.last().unwrap();
            let x = x.replace('+', "").parse().unwrap();
            let y = y.replace('+', "").parse().unwrap();
            return Instruction::From(
                target.to_string(),
                Coordinate { x, y },
                delta_from.to_string(),
            );
        } else {
            panic!("Bad coordinates for From instruction");
        }
    }

    // Remaining is Between
    let first = parts[3].to_string();
    let last = parts.last().unwrap().to_string();

    Instruction::Between(target.to_string(), first, last)
}

fn get_instructions(input: &[String]) -> Vec<Instruction> {
    input.iter().map(|line| parse_line(line)).collect()
}

fn construct_map(instructions: &[Instruction]) -> BiMap<Coordinate, &str> {
    let mut map = BiMap::<Coordinate, &str>::new();

    // First go through all At instructions since they are easy
    instructions
        .iter()
        .filter(|i| matches!(i, Instruction::At(..)))
        .for_each(|i| {
            let Instruction::At(target, coordinate) = i else {
                unreachable!();
            };
            map.insert(coordinate.to_owned(), target);
        });

    // Then continuously iterate through the remaining until we have the entire map
    let mut remaining_instructions: Vec<&Instruction> = instructions
        .iter()
        .filter(|i| !matches!(i, Instruction::At(..)))
        .collect();

    while !remaining_instructions.is_empty() {
        if map.contains_right("SHOVEL") {
            break;
        }

        // Go through and solve any instructions, removing those that have been solved
        remaining_instructions.retain(|i| match &i {
            Instruction::At(..) => unreachable!("how did we get an At here"),
            Instruction::From(target, delta, from) => {
                if let Some(from_coordinate) = map.get_by_right(from.as_str()) {
                    let target_coordinate = *from_coordinate + *delta;
                    map.insert(target_coordinate, target);
                }
                !map.contains_right(from.as_str())
            }
            Instruction::Between(target, a, b) => {
                if let Some(a_coordinate) = map.get_by_right(a.as_str())
                    && let Some(b_coordinate) = map.get_by_right(b.as_str())
                {
                    let target_coordinate = Coordinate::between(*a_coordinate, *b_coordinate);
                    map.insert(target_coordinate, target);
                }
                !(map.contains_right(a.as_str()) && map.contains_right(b.as_str()))
            }
        });
    }

    map
}
