use helpers::*;

mod tests;

aoc_main!();

fn part_1(input: &[String]) -> i64 {
    input
        .iter()
        .map(|barcode| get_instruction_count(&barcode) as i64)
        .sum()
}

fn part_2(input: &[String]) -> i64 {
    get_instruction_count(&input.join("")) as i64
}

fn get_instruction_count(barcode: &str) -> usize {
    (1..=barcode.len())
        .find(|&i| constructable(barcode, i))
        .unwrap_or(barcode.len())
}

fn constructable(barcode: &str, chunk_len: usize) -> bool {
    let binding = barcode.chars().collect::<Vec<char>>();
    let chunks: Vec<_> = binding.chunks(chunk_len).collect();

    // For each column, see if all letters match (or are wildcards)
    (0..chunk_len).all(|idx| {
        let letters: Vec<char> = chunks
            .iter()
            .map(|chunk| {
                if idx < chunk.len() {
                    Some(chunk[idx])
                } else {
                    None
                }
            })
            .flatten()
            .filter(|&c| c != '?')
            .collect();
        letters
            .first()
            .map_or(true, |first| letters.iter().all(|other| other == first))
    })
}
