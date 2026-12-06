#[cfg(test)]
mod tests {
    use crate::*;
    use helpers::get_input;

    #[test]
    fn sample_input() {
        let input = get_input("sample-input.txt");
        assert_eq!(part_1(&input), 6);

        // Hardcoded values for sample input
        let known_coordinates: HashMap<i64, (i64, i64)> =
            HashMap::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);
        assert_eq!(pt2_inner(&input, &known_coordinates, 7), "12,22");
    }

    #[test]
    fn puzzle_input() {
        let input = get_input("puzzle-input.txt");
        assert_eq!(part_1(&input), 1079);
        assert_eq!(part_2(&input), "31,40");
    }
}
