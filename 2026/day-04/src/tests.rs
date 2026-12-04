#[cfg(test)]
mod tests {
    use crate::*;
    use helpers::get_input;

    #[test]
    fn sample_input() {
        let input = get_input("sample-input.txt");
        assert_eq!(part_1(&input), 16);

        let input = get_input("sample-input-2.txt");
        assert_eq!(part_2(&input), 16);
    }

    #[test]
    fn puzzle_input() {
        let input = get_input("puzzle-input.txt");
        assert_eq!(part_1(&input), 7934);
        assert_eq!(part_2(&input), 1684);
    }
}
