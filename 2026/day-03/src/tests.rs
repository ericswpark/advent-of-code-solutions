#[cfg(test)]
mod tests {
    use crate::*;
    use helpers::get_input;

    #[test]
    fn sample_input() {
        (1..=4).for_each(|i| {
            let input = get_input(&format!("sample-input-{}.txt", i));
            println!("Testing test case {}", i);
            assert_eq!(part_1(&input), 1);
        });

        (5..=8).for_each(|i| {
            let input = get_input(&format!("sample-input-{}.txt", i));
            println!("Testing test case {}", i);
            assert_eq!(part_1(&input), 2);
        });

        let input = get_input("sample-input-9.txt");
        assert_eq!(part_1(&input), 5);

        let input = get_input("sample-input-10.txt");
        assert_eq!(part_1(&input), 30);
    }

    #[test]
    fn puzzle_input() {
        let input = get_input("puzzle-input.txt");
        assert_eq!(part_1(&input), 392);
        //assert_eq!(part_2(&input), 171338496);
    }
}
