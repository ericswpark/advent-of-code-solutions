use std::{
    fmt::Display,
    ops::{Add, Sub},
};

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

impl Sub for Coordinate {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: rhs.x - self.x,
            y: rhs.y - self.y,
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

    // return - a - b
    fn to_left_by(a: Self, b: Self) -> Self {
        let delta = b - a;
        a - delta
    }

    // a - b - return
    fn to_right_by(a: Self, b: Self) -> Self {
        let delta = b - a;
        b + delta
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

    const FINAL_TARGET: &str = "SHOVEL";
    let map = construct_map(&instructions, FINAL_TARGET);
    map.get_by_right(FINAL_TARGET).unwrap().to_string()
}

fn part_2(input: &[String]) -> String {
    let instructions = get_instructions(input);

    const FINAL_TARGET: &str = "X";
    let map = construct_map(&instructions, FINAL_TARGET);
    map.get_by_right(FINAL_TARGET).unwrap().to_string()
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

fn construct_map<'a>(
    instructions: &'a [Instruction],
    final_target: &'static str,
) -> BiMap<Coordinate, &'a str> {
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
        if map.contains_right(final_target) {
            break;
        }

        // Go through and solve any instructions, removing those that have been solved
        remaining_instructions.retain(|i| match &i {
            Instruction::At(..) => unreachable!("how did we get an At here"),
            Instruction::From(target, delta, from) => {
                if let Some(from_coordinate) = map.get_by_right(from.as_str()) {
                    let target_coordinate = *from_coordinate + *delta;
                    map.insert(target_coordinate, target);
                    return false;
                } else if let Some(target_coordinate) = map.get_by_right(target.as_str()) {
                    let from_coordinate = *target_coordinate + *delta;
                    map.insert(from_coordinate, from);
                    return false;
                }
                true
            }
            Instruction::Between(target, a, b) => {
                let target_coordinate = map.get_by_right(target.as_str());
                let a_coordinate = map.get_by_right(a.as_str());
                let b_coordinate = map.get_by_right(b.as_str());

                if [target_coordinate, a_coordinate, b_coordinate]
                    .iter()
                    .filter(|x| x.is_some())
                    .count()
                    >= 2
                {
                    if target_coordinate.is_none() {
                        let target_coordinate =
                            Coordinate::between(*a_coordinate.unwrap(), *b_coordinate.unwrap());
                        map.insert(target_coordinate, target);
                    } else if a_coordinate.is_none() {
                        let a_coordinate = Coordinate::to_left_by(
                            *target_coordinate.unwrap(),
                            *b_coordinate.unwrap(),
                        );
                        map.insert(a_coordinate, a);
                    } else if b_coordinate.is_none() {
                        let b_coordinate = Coordinate::to_right_by(
                            *a_coordinate.unwrap(),
                            *target_coordinate.unwrap(),
                        );
                        map.insert(b_coordinate, b);
                    }

                    return false;
                }
                true
            }
        });
    }

    map
}
