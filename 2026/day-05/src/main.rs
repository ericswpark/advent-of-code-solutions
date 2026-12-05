use std::collections::HashSet;

use helpers::*;

use crate::Operation::*;

mod tests;

aoc_main!();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Button {
    operation: Operation,
    amount: Option<i64>,
    from: Option<i64>,
    to: Option<i64>,
}

impl Button {
    fn new(op: Operation) -> Self {
        Button {
            operation: op,
            amount: None,
            from: None,
            to: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    Backspace,
}

fn part_1(input: &[String]) -> i64 {
    let buttons = get_buttons(&input[0]);
    let mut numbers: HashSet<i64> = HashSet::new();

    for b1 in &buttons {
        numbers.insert(microwave(0, &[*b1]));

        for b2 in &buttons {
            numbers.insert(microwave(0, &[*b1, *b2]));

            for b3 in &buttons {
                numbers.insert(microwave(0, &[*b1, *b2, *b3]));
            }
        }
    }

    numbers.into_iter().sum()
}

fn part_2(input: &[String]) -> i64 {
    let buttons = get_buttons(&input[0]);
    let mut numbers: HashSet<i64> = HashSet::new();
    numbers.insert(0);

    loop {
        let mut found = false;
        buttons.iter().for_each(|button| {
            let mut new_numbers = HashSet::new();
            numbers.iter().for_each(|num| {
                let new = microwave(*num, &[*button]);

                if new > 9999 {
                    return;
                }

                if !numbers.contains(&new) {
                    found = true;
                    new_numbers.insert(new);
                }
            });

            numbers.extend(new_numbers);
        });
        if !found {
            break;
        }
    }
    numbers.into_iter().sum()
}

fn get_buttons(s: &str) -> Vec<Button> {
    let raw_buttons: Vec<&str> = s.split(' ').collect();
    raw_buttons
        .into_iter()
        .map(|raw_button| match &raw_button[1..raw_button.len() - 1] {
            "oct" => Button {
                operation: Octal,
                amount: None,
                from: None,
                to: None,
            },
            "bksp" => Button {
                operation: Backspace,
                amount: None,
                from: None,
                to: None,
            },
            other_op => {
                if other_op.contains("->") {
                    let (from, to) = other_op
                        .split_once("->")
                        .map(|s| (s.0.parse::<i64>().ok(), s.1.parse::<i64>().ok()))
                        .unwrap();
                    return Button {
                        operation: Replace,
                        amount: None,
                        from,
                        to,
                    };
                } else if other_op.contains("*") {
                    return Button {
                        operation: Multiply,
                        amount: Some(other_op[1..].parse::<i64>().unwrap()),
                        from: None,
                        to: None,
                    };
                } else if other_op.contains("/") {
                    return Button {
                        operation: Divide,
                        amount: Some(other_op[1..].parse::<i64>().unwrap()),
                        from: None,
                        to: None,
                    };
                }
                return Button {
                    operation: Append,
                    amount: Some(other_op.parse::<i64>().unwrap()),
                    from: None,
                    to: None,
                };
            }
        })
        .collect()
}

fn microwave(start: i64, buttons: &[Button]) -> i64 {
    let mut result = start;

    for button in buttons {
        match button.operation {
            Append => {
                result = result * 10 + button.amount.unwrap();
            }
            Multiply => {
                result *= button.amount.unwrap();
            }
            Divide => {
                result /= button.amount.unwrap();
            }
            Replace => {
                result = result
                    .to_string()
                    .replace(
                        &button.from.unwrap().to_string(),
                        &button.to.unwrap().to_string(),
                    )
                    .parse()
                    .unwrap();
            }
            Octal => {
                let mut octal_form = String::new();
                while result > 0 {
                    octal_form = (result % 8).to_string() + &octal_form;
                    result /= 8;
                }
                result = octal_form.parse().unwrap_or(0);
            }
            Backspace => {
                result /= 10;
            }
        }
    }
    result
}
