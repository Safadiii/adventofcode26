use std::fs;
use std::io;

pub fn solve() -> io::Result<()> {
    let mut contents = fs::read_to_string("src/day4/list.txt")?;
    contents.retain(|c| !c.is_whitespace());
    let mut n_instructions = 0;

    for line in contents.lines() {
        let bytes = line.as_bytes();
        let mut result = line.to_string();

        for len in 1..=bytes.len() {
            let mut prefix = vec![b'?'; len];

            let valid = bytes.iter().enumerate().all(|(idx, &ch)| {
                let pos = idx % len;
                if ch == b'?' {
                    true
                } else if prefix[pos] == b'?' {
                    prefix[pos] = ch;
                    true
                } else {
                    prefix[pos] == ch
                }
            });

            if valid {
                result = String::from_utf8(prefix).unwrap();
                break;
            }
        }
        println!("{}", result);
        n_instructions += result.len();
    }

    println!("{}", n_instructions);
    Ok(())
}