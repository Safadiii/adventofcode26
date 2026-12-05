use std::{collections::HashSet, fs, io};
use crate::day5::utils::{Actions, apply_actions, apply_actions_modified, map_input_actions};

pub fn solve() -> io::Result<()> {
    let contents = fs::read_to_string("src/day5/list.txt")?;

    let vec = map_input_actions(contents);

    let max_presses = 40;

    let numbers = (0..max_presses).fold(
        HashSet::from([0u32]),
        |mut acc, _| {
            let mut new_numbers = HashSet::new();

            for &value in &acc {
                for action in &vec {
                    new_numbers.insert(apply_actions_modified(action, value));
                }
            }

            acc.extend(new_numbers);
            acc
        }
    );

    let results: u32 = numbers.into_iter().sum();

    println!("{:?}", results);

    Ok(())
}