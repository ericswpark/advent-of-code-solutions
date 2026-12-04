use helpers::*;

mod tests;

aoc_main!();

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn part_1(input: &[String]) -> i64 {
    input
        .iter()
        .map(|barcode| {
    let cnt = get_instruction_count(&barcode);
println!("count: {cnt}");

    cnt})
        .sum()
}

fn part_2(input: &[String]) -> i64 {
    todo!();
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
