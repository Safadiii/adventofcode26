use std::{fs, io, println};

use crate::day11::utils::{parse_accumalator, parse_line};

pub fn solve() -> io::Result<()> {
    let content = fs::read_to_string("src/day11/sample.txt")?;
    let lines = content.lines();
    let mut starting_register: i128 = 498;

    for line in lines {
        let x = parse_line(line, starting_register);
        starting_register = parse_accumalator(&x, starting_register);
    }

    println!("{}", starting_register);
    Ok(())
}