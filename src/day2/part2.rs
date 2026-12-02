use std::cmp::max;
use std::{fs, io};
use std::collections::HashMap;


/*
Greedy approach always pick the largest distance
First put all chars with their count in hashmap to use later;
*/
pub fn part2() ->  io::Result<()> {
    let contents = fs::read_to_string("src/day2/list1.txt")?;
    let contents = contents.trim();
    let sequence = String::from("roygbv");

    let mut curr_index = 0;
    let mut steps = 0;
    let mut final_string = String::new();

    /* Build the hashmap */
    let mut hashmap: HashMap<char, u32> = HashMap::new();

    contents.chars().into_iter().for_each(
        |x| {
            hashmap.entry(x).and_modify(|value| *value += 1).or_insert(1);
        }
    );


    while contents.len() != final_string.len() {
        let (mut ch,mut max_steps) = ('r', 0);
        for c in sequence.chars() {
            let step = (6 + sequence.find(c).unwrap() - curr_index - 1) % 6 + 1;
            if step > max_steps {
                if hashmap.contains_key(&c) && *hashmap.get(&c).unwrap() >= 1 {
                    max_steps = step;
                    ch = c;
                } else {
                    continue;
                }
            }
        }
        final_string.push(ch);
        steps += max_steps;
        curr_index = sequence.find(ch).unwrap();
        hashmap.entry(ch).and_modify(|count| if *count >= 1 {*count -= 1} else {*count=0});
    }

    println!("{}", steps);

    Ok(())
}