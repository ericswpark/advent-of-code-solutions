use std::{
    collections::HashMap,
    fmt::Display,
    ops::{Add, Sub},
};

use bimap::BiMap;

use helpers::*;
use z3::{
    Solver,
    ast::{Ast, Int, Real},
};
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
    solve_for(&instructions, FINAL_TARGET).to_string()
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
                    if let Some(a_coordinate) = a_coordinate
                        && let Some(b_coordinate) = b_coordinate
                    {
                        let target_coordinate = Coordinate::between(*a_coordinate, *b_coordinate);
                        map.insert(target_coordinate, target);
                    } else if let Some(target_coordinate) = target_coordinate
                        && let Some(b_coordinate) = b_coordinate
                    {
                        let a_coordinate =
                            Coordinate::to_left_by(*target_coordinate, *b_coordinate);
                        map.insert(a_coordinate, a);
                    } else {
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

fn solve_for(instructions: &[Instruction], final_target: &'static str) -> Coordinate {
    // letter, bool (x: true, y: false) -> Z3 Int
    let mut z3_const_map: HashMap<(String, bool), Real> = HashMap::new();
    let solver = Solver::new();

    let mut get_int_entry = |target: &str, x: bool| {
        z3_const_map
            .entry((target.to_string(), x))
            .or_insert(Real::fresh_const(&format!(
                "{}_{}",
                target,
                if x { 'x' } else { 'y' }
            )))
            .clone()
    };

    let mut get_int_pair =
        |target: &str| (get_int_entry(target, true), get_int_entry(target, false));

    for instruction in instructions {
        match &instruction {
            Instruction::At(target, coordinate) => {
                let (target_x, target_y) = get_int_pair(target);
                solver.assert(target_x.eq(Real::from_int(&Int::from_i64(coordinate.x))));
                solver.assert(target_y.eq(Real::from_int(&Int::from_i64(coordinate.y))));
            }
            Instruction::From(target, delta, from) => {
                let (target_x, target_y) = get_int_pair(target);
                let (from_x, from_y) = get_int_pair(from);
                solver.assert((&target_x - &from_x).eq(Real::from_int(&Int::from_i64(delta.x))));
                solver.assert((&target_y - &from_y).eq(Real::from_int(&Int::from_i64(delta.y))));
            }
            Instruction::Between(target, a, b) => {
                let (target_x, target_y) = get_int_pair(target);
                let (a_x, a_y) = get_int_pair(a);
                let (b_x, b_y) = get_int_pair(b);

                solver.assert(
                    (&a_x + &b_x)
                        .div(Real::from_int(&Int::from_i64(2)))
                        .eq(&target_x),
                );
                solver.assert(
                    (&a_y + &b_y)
                        .div(Real::from_int(&Int::from_i64(2)))
                        .eq(&target_y),
                );
            }
        }
    }

    let final_target_x = z3_const_map.get(&(final_target.to_string(), true)).unwrap();
    let final_target_y = z3_const_map
        .get(&(final_target.to_string(), false))
        .unwrap();

    let solutions: Vec<_> = solver
        .solutions([final_target_x, final_target_y], false)
        .collect();

    if solutions.len() > 1 {
        panic!("more than one solution found for {}", final_target);
    }

    let solution: Vec<i64> = solutions
        .first()
        .unwrap()
        .iter()
        .map(|i| i.to_int().simplify().as_i64().unwrap())
        .collect();
    let x = solution[0];
    let y = solution[1];
    Coordinate { x, y }
}
