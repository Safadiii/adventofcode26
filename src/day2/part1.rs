use std::{fs, io};

pub fn part1() ->  io::Result<()> {
    let contents = fs::read_to_string("src/day2/list1.txt")?;
    let sequence = String::from("roygbv");
    let mut curr_index = 0;
    let mut steps = 0;

    for c in contents.chars() {
        let mut move_steps = 0;
        match c {
            'r' => {move_steps += 6 - curr_index;}
            'o' => {move_steps += (6-curr_index) + 1;}
            'y' => {move_steps += (6 - curr_index) + 2;}
            'g' => {move_steps += (6 - curr_index) + 3;}
            'b' => {move_steps += (6 - curr_index) + 4;}
            'v' => {move_steps += (6 - curr_index) + 5;}
            _ => {continue;}
        }
        curr_index = sequence.find(c).unwrap();
        if move_steps % 6 == 0 {
            steps += 6;
        }
        move_steps %= 6;
        steps += move_steps;

    }

    println!("{}", steps);

    Ok(())
}