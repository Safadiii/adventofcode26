use std::fs;
use std::io;
use std::collections::HashMap;

fn part1() -> io::Result<()> {
    let contents = fs::read_to_string("src/day1/list1.txt")?;
    let mut hashmap: HashMap<u32, u32> = HashMap::new();


    let _ = contents.split('\n').for_each(|x| {
        let u: u32 = x.parse().unwrap();
        hashmap.entry(u).and_modify(|counter| *counter += 1).or_insert(1);
    }
    );


    let final_result: u32 = hashmap.iter().fold(Vec::with_capacity(4), |mut top, (k, v)| {
        top.push((k, v));
        top.sort_by(|a, b| b.1.cmp(a.1));
        top.truncate(3);
        top
    }).into_iter().map(|(a, _)| a).product();

    println!("{}", final_result);
    Ok(())
}
