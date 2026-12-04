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

    for chunk in chunks.iter() {
        for cmp_chunk in chunks.iter() {
            for (cidx, ch) in chunk.iter().enumerate() {
                for (didx, dch) in cmp_chunk.iter().enumerate() {
                    if cidx >= cmp_chunk.len() || didx >= chunk.len() {
                        break;
                    }

                    if cidx != didx || *ch == '?' || *dch == '?' {
                        continue;
                    }

                    if *ch != *dch {
                        return false;
                    }
                }
            }
        }
    }

    true
}
