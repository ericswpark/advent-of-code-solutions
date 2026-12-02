#[cfg(test)]
mod tests {
    use crate::*;
    use helpers::get_input;

    #[test]
    fn sample_input() {
        let input = get_input("sample-input.txt");
        assert_eq!(part_1(&input), 16);
    }

    #[test]
    fn part_2_tests() {
        let input = ["rybryb".to_string()];
        assert_eq!(part_2(&input), 32);

        let input = ["vrvbvg".to_string()];
        assert_eq!(part_2(&input), 33);

        let input = ["groovyyoyo".to_string()];
        assert_eq!(part_2(&input), 55);

        let input = ["roygbvroygbvroygbv".to_string()];
        assert_eq!(part_2(&input), 103);
    }

    #[test]
    fn puzzle_input() {
        let input = get_input("puzzle-input.txt");
        assert_eq!(part_1(&input), 3865);
        assert_eq!(part_2(&input), 6271);
    }
}
