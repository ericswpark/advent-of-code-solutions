#[cfg(test)]
mod tests {
    use crate::*;
    use helpers::get_input;

    #[test]
    fn sample_input() {
        let input = get_input("sample-input.txt");
        assert_eq!(part_1(&input), 290521);
        //assert_eq!(part_2(&input), "edebcaac");
    }

    #[test]
    fn sample_input_2() {
        let input = get_input("sample-input-2.txt");
        assert_eq!(part_1(&input), 50104);
        //assert_eq!(part_2(&input), "edebcaac");
    }

    #[test]
    fn sample_input_3() {
        let input = get_input("sample-input-3.txt");
        assert_eq!(part_1(&input), 1853455);
        //assert_eq!(part_2(&input), "edebcaac");
    }

    #[test]
    fn puzzle_input() {
        let input = get_input("puzzle-input.txt");
        assert_eq!(part_1(&input), 7975420938);
        //assert_eq!(part_2(&input), "stfwncjtqstfwjcq");
    }
}
