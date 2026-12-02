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
        _ => panic!("bad waypoint or instruction")
    }
}

fn part_1(input: &[String]) -> i64 {
    let instructions: Vec<char> = input[0].chars().collect();
    let mut total_distance = 0;
    let mut current = 'r';

    for instruction in instructions {
        let mut distance = (get_mapping(instruction) - get_mapping(current));
        if distance <= 0 { distance += 6; }
        total_distance += distance;
        current = instruction;
    }
    
    total_distance
}

fn part_2(input: &[String]) -> i64 {
    todo!()
}
