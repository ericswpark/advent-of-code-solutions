use helpers::*;

mod tests;

aoc_main!();

#[derive(Debug, Clone, Copy)]
struct Coordinate {
    row: usize,
    col: usize,
}

fn part_1(input: &[String]) -> i64 {
    let map = parse_map(input);
    get_square_count(&map) as i64
}

fn part_2(input: &[String]) -> i64 {
    let map = parse_map(input);
    get_all_square_count(&map) as i64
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
    map[start.row]
        .iter()
        .enumerate()
        .skip(start.col + 1)
        .map(
            |(c_col_idx, candidate)| {
                if *candidate { Some(c_col_idx) } else { None }
            },
        )
        .flatten()
        .collect()
}

fn get_all_side_candidates(start: Coordinate, map: &[Vec<bool>]) -> Vec<Coordinate> {
    map.iter()
        .enumerate()
        .skip(start.row)
        .map(|(c_row_idx, candidate_row)| {
            candidate_row
                .iter()
                .enumerate()
                .skip(start.col + 1)
                .map(|(c_col_idx, candidate)| {
                    if *candidate {
                        Some(Coordinate {
                            row: c_row_idx,
                            col: c_col_idx,
                        })
                    } else {
                        None
                    }
                })
                .flatten()
                .collect::<Vec<Coordinate>>()
        })
        .flatten()
        .collect()
}

fn is_candidate_square(top_left: Coordinate, top_right: Coordinate, map: &[Vec<bool>]) -> bool {
    let side_len = top_right.col - top_left.col;
    if side_len >= map.len() - top_left.row {
        return false;
    }
    map[top_left.row + side_len][top_left.col] && map[top_right.row + side_len][top_right.col]
}

fn is_candidate_all_square(top_left: Coordinate, top_right: Coordinate, map: &[Vec<bool>]) -> bool {
    let right_len = top_right.col - top_left.col;
    let down_len = top_right.row - top_left.row;

    if top_left.col < down_len {
        return false;
    }
    let bottom_left = Coordinate {
        row: top_left.row + right_len,
        col: top_left.col - down_len,
    };
    if bottom_left.row >= map.len() {
        return false;
    }

    if top_right.col < down_len {
        return false;
    }
    let bottom_right = Coordinate {
        row: top_right.row + right_len,
        col: top_right.col - down_len,
    };
    if bottom_right.row >= map.len() {
        return false;
    }

    map[bottom_left.row][bottom_left.col] && map[bottom_right.row][bottom_right.col]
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

fn get_all_square_count(map: &[Vec<bool>]) -> usize {
    map.iter()
        .enumerate()
        .map(|(row_idx, row)| {
            row.iter()
                .enumerate()
                .map(|(col_idx, plot)| {
                    if !*plot {
                        return 0;
                    }
                    get_all_side_candidates(
                        Coordinate {
                            row: row_idx,
                            col: col_idx,
                        },
                        &map,
                    )
                    .iter()
                    .map(|candidate| {
                        is_candidate_all_square(
                            Coordinate {
                                row: row_idx,
                                col: col_idx,
                            },
                            *candidate,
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
