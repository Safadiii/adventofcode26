use std::{fs, io, print};

pub fn solve() -> io::Result<()> {
    let content = fs::read_to_string("src/day8/input.txt")?;

    let mut lines = content.lines(); // iterator over lines

    let mut seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();

    let mut password_start: u128 = lines.next().unwrap().strip_prefix("Password start: ").unwrap().parse().unwrap();

    password_start += 100000000000000;

    let password_length: u128 = lines.next().unwrap().strip_prefix("Password length: ").unwrap().parse().unwrap();

    println!("{}, {}, {}", seed, password_start, password_length);
    let mut n: usize = 0;


    let password: String = (password_start-1..password_start + password_length-1)
        .map(|i| char_at(seed, i as u128))
        .collect();

    println!("{password}");
    Ok(())
}


fn char_at(seed: &str, target: u128) -> char {
    let seed_len = seed.len() as u128;

    // Find the number of steps needed to reach target.
    let mut lengths = vec![seed_len];
    let mut n = 1u128;

    while *lengths.last().unwrap() <= target {
        let next = lengths.last().unwrap() + n;
        lengths.push(next);
        n += 1;
    }

    // Walk backwards through the construction.
    let mut pos = target;

    for step in (1..lengths.len()).rev() {
        let previous_len = lengths[step - 1];
        let current_step = step as u128;

        if pos >= previous_len {
            pos = previous_len + 2 * current_step - 2 - pos;
        }
    }

    seed.as_bytes()[pos as usize] as char
}
