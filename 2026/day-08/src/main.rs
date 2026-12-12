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

fn part_2(input: &[String]) -> String {
    let mut configuration = build_configuration(input);
    configuration.start += 100000000000000;

    ((configuration.start - 1)..(configuration.start + configuration.length - 1))
        .into_iter()
        .map(|i| {
            let small_index = lower_index_num(&configuration, i);
            configuration.seed.chars().nth(small_index).unwrap()
        })
        .collect()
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

fn get_chunk_number(config: &Configuration, index: usize) -> usize {
    if index < config.seed.len() {
        return 0;
    }

    let seed_len = config.seed.len();
    let mut current_chunk_num = 0;

    while (current_chunk_num * (current_chunk_num + 1) / 2) + seed_len < index + 1 {
        current_chunk_num += 1;
    }

    current_chunk_num
}

fn lower_index_num(config: &Configuration, index: usize) -> usize {
    let mut current_index = index;

    while current_index >= config.seed.len() {
        let current_chunk = get_chunk_number(config, current_index);
        let offset =
            ((current_chunk * (current_chunk + 1) / 2) + config.seed.len()) - current_index - 1;

        // Calculate new smaller index to find
        current_index = current_chunk + offset - 1;
    }

    current_index
}
