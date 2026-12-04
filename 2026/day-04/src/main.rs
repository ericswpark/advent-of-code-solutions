use helpers::*;

mod tests;

aoc_main!();

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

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

    for chunk_len in (1..=barcode_len) {
        if o_constructable(barcode, chunk_len) {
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
        let substr = &barcode[0..substr_len];

        let candidates = get_candidates(substr);

        for candidate in candidates {
            if constructable(barcode, &candidate) {
                return substr_len as i64;
            }
        }
    }

    barcode.len() as i64
}

fn get_candidates(str: &str) -> Vec<String> {
    if str.len() == 0 {
        return vec![];
    }

    if str.len() == 1 {
        match str.chars().nth(0).unwrap() {
            '?' => {
                return COLORS.map(|ch| ch.to_string()).into_iter().collect();
            }
            ch => return vec![ch.to_string()],
        }
    }

    // Strip first character, then recurse
    let substr = &str[1..];
    let substr_candidates = get_candidates(substr);

    // Combine
    match str.chars().nth(0).unwrap() {
        '?' => {
            return COLORS
                .iter()
                .map(|&ch| {
                    substr_candidates
                        .iter()
                        .map(move |candidate| ch.to_string() + candidate)
                })
                .flatten()
                .collect();
        }
        ch => {
            return substr_candidates
                .iter()
                .map(move |candidate| ch.to_string() + candidate)
                .collect();
        }
    }
}

fn constructable(barcode: &str, substr: &str) -> bool {
    for barcode_chunk in barcode.chars().collect::<Vec<char>>().chunks(substr.len()) {
        for (sidx, chstr) in substr.chars().enumerate() {
            if sidx >= barcode_chunk.len() {
                return true;
            }

            if chstr == '?' || barcode_chunk[sidx] == '?' {
                continue;
            }

            if barcode_chunk[sidx] != chstr {
                return false;
            }
        }
    }

    true
}

fn o_constructable(barcode: &str, chunk_len: usize) -> bool {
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
