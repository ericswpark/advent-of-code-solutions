#[cfg(test)]
mod tests {
    use crate::*;
    use helpers::get_input;

    #[test]
    fn sample_input() {
        (1..=4).for_each(|i| {
            let input = get_input(&format!("sample-input-{}.txt", i));
            assert_eq!(part_1(&input), 1);
        });

        (5..=8).for_each(|i| {
            let input = get_input(&format!("sample-input-{}.txt", i));
            assert_eq!(part_1(&input), 2);
        });

        let input = get_input("sample-input-9.txt");
        assert_eq!(part_1(&input), 5);

        let input = get_input("sample-input-10.txt");
        assert_eq!(part_1(&input), 30);

        // PART 2

        let input = get_input("sample-input-1.txt");
        assert_eq!(part_2(&input), 1);

        (11..=13).for_each(|i| {
            let input = get_input(&format!("sample-input-{}.txt", i));
            assert_eq!(part_2(&input), 1);
        });

        (14..=15).for_each(|i| {
            let input = get_input(&format!("sample-input-{}.txt", i));
            assert_eq!(part_2(&input), 6);
        });

        let input = get_input("sample-input-16.txt");
        assert_eq!(part_2(&input), 5);

        let input = get_input("sample-input-17.txt");
        assert_eq!(part_2(&input), 196);
    }

    #[test]
    fn puzzle_input() {
        let input = get_input("puzzle-input.txt");
        assert_eq!(part_1(&input), 392);
        assert_eq!(part_2(&input), 1976);
    }
}
