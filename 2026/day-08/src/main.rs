use helpers::*;

mod tests;

#[derive(Debug, Clone)]
struct Configuration {
    seed: String,
    start: usize,
    length: usize,
}

aoc_main!();

fn part_1(input: &[String]) -> String {
    let configuration = build_configuration(input);
    let pw = build_password_string(&configuration);
    pw[(configuration.start - 1)..(configuration.start + configuration.length - 1)].to_owned()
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

fn build_password_string(config: &Configuration) -> String {
    let mut seed = config.seed.clone();
    let mut current_copy_iteration = 1;

    while seed.len() < config.start + config.length {
        let append_str = seed[(current_copy_iteration - 1)..(current_copy_iteration * 2 - 1)]
            .to_owned()
            .chars()
            .rev()
            .collect::<String>();
        seed += &append_str;
        current_copy_iteration += 1;
    }

    seed
}
