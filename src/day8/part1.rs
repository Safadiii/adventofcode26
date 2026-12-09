use std::{fs, io, print};

pub fn solve() -> io::Result<()> {
    let content = fs::read_to_string("src/day8/input.txt")?;

    let mut lines = content.lines(); // iterator over lines

    let mut seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap().to_string();

    let password_start: usize = lines.next().unwrap().strip_prefix("Password start: ").unwrap().parse().unwrap();

    let password_length: usize = lines.next().unwrap().strip_prefix("Password length: ").unwrap().parse().unwrap();

    println!("{}, {}, {}", seed, password_start, password_length);
    let mut n: usize = 0;


    while seed.len() < password_start + password_length {
        let partition: String = String::from(&seed[n..2*n+1]);
        seed.extend(partition.chars().rev());


        println!("{}", seed);
        n += 1;
    }

    let result = &seed[password_start-1..password_start+password_length-1];
    println!("{}", result);
    Ok(())
}