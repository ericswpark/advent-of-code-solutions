use helpers::*;

mod tests;

aoc_main!();

struct Coordinate {
    row: usize,
    col: usize,
}

fn part_1(input: &[String]) -> i64 {
    let map = parse_map(input);
    get_square_count(&map) as i64
}

fn part_2(input: &[String]) -> i64 {
    todo!()
}

fn parse_map(input: &[String]) -> Vec<Vec<bool>> {
    input
        .iter()
        .map(|row_str| {
            row_str
                .chars()
                .map(|plot_str| match plot_str {
                    '#' => true,
                    '.' => false,
                    _ => panic!("bad plot data in map"),
                })
                .collect()
        })
        .collect()
}

fn get_side_candidates(start: Coordinate, map: &[Vec<bool>]) -> Vec<usize> {
    let mut candidates = Vec::new();

    for (c_col_idx, candidate) in map[start.row].iter().enumerate() {
        if c_col_idx <= start.col {
            continue;
        }

        if *candidate {
            candidates.push(c_col_idx);
        }
    }

    candidates
}

fn is_candidate_square(top_left: Coordinate, top_right: Coordinate, map: &[Vec<bool>]) -> bool {
    let side_len = top_right.col - top_left.col;

    if side_len >= map.len() - top_left.row {
        return false;
    }

    map[top_left.row + side_len][top_left.col] && map[top_right.row + side_len][top_right.col]
}

fn get_square_count(map: &[Vec<bool>]) -> usize {
    map.iter()
        .enumerate()
        .map(|(row_idx, row)| {
            row.iter()
                .enumerate()
                .map(|(col_idx, plot)| {
                    if !*plot {
                        return 0;
                    }
                    get_side_candidates(
                        Coordinate {
                            row: row_idx,
                            col: col_idx,
                        },
                        &map,
                    )
                    .iter()
                    .map(|candidate| {
                        is_candidate_square(
                            Coordinate {
                                row: row_idx,
                                col: col_idx,
                            },
                            Coordinate {
                                row: row_idx,
                                col: *candidate,
                            },
                            &map,
                        )
                    })
                    .filter(|b| *b)
                    .count()
                })
                .sum::<usize>()
        })
        .sum()
}
