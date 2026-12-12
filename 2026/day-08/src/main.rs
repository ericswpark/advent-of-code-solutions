use helpers::*;

mod tests;

struct Configuration {
    seed: String,
    start: usize,
    length: usize,
}

aoc_main!();

fn part_1(input: &[String]) -> String {
    let configuration = build_configuration(input);

    let mut seed = configuration.seed;
    let mut current_copy_iteration = 1;

    while seed.len() < configuration.start + configuration.length {
        let append_str = seed[(current_copy_iteration - 1)..(current_copy_iteration * 2 - 1)]
            .to_owned()
            .chars()
            .rev()
            .collect::<String>();
        seed += &append_str;
        current_copy_iteration += 1;
    }

    // Read final password
    seed[(configuration.start - 1)..(configuration.start + configuration.length - 1)].to_owned()
}

fn part_2(input: &[String]) -> i64 {
    todo!();
}

const DELIMITER: &str = ": ";

fn build_configuration(input: &[String]) -> Configuration {
    let seed: &str = input[0].split(DELIMITER).last().unwrap();
    let start: usize = input[1].split(DELIMITER).last().unwrap().parse().unwrap();
    let length: usize = input[2].split(DELIMITER).last().unwrap().parse().unwrap();

    Configuration {
        seed: seed.to_string(),
        start,
        length,
    }
}
