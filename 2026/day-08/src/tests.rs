#[cfg(test)]
mod tests {
    use crate::*;
    use helpers::get_input;

    #[test]
    fn sample_input() {
        let input = get_input("sample-input.txt");
        assert_eq!(part_1(&input), "dceacbed");
        assert_eq!(part_2(&input), "edebcaac");
    }

    #[test]
    fn puzzle_input() {
        let input = get_input("puzzle-input.txt");
        assert_eq!(part_1(&input), "stnqtjcnqfwjcnsn");
        assert_eq!(part_2(&input), "stfwncjtqstfwjcq");
    }

    #[test]
    fn test_get_chunk_number() {
        let config = Configuration {
            seed: "abcde".to_string(),
            length: 60,
            start: 8,
        };

        assert_eq!(get_chunk_number(&config, 11), 4);
    }
}
