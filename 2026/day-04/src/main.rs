use helpers::*;

mod tests;

aoc_main!();

fn part_1(input: &[String]) -> i64 {
    input
        .iter()
        .map(|barcode| get_instruction_count(&barcode))
        .sum()
}

fn part_2(input: &[String]) -> i64 {
    let str = input.join("");
    get_o_instruction_count(&str) as i64
}

fn get_o_instruction_count(barcode: &str) -> usize {
    let barcode_len = barcode.len();

    for chunk_len in 1..=barcode_len {
        if constructable(barcode, chunk_len) {
            return chunk_len;
        }
    }

    barcode_len
}

fn get_instruction_count(barcode: &str) -> i64 {
    if barcode.chars().all(|c| c == '?') {
        return 1;
    }

    for substr_len in 1..=barcode.len() {
        if constructable(barcode, substr_len) {
            return substr_len as i64;
        }
    }

    barcode.len() as i64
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

                    if cidx != didx {
                        continue;
                    }

                    if *ch == '?' || *dch == '?' {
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
