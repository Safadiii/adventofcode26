use std::{fs, io, println};

pub fn solve() -> io::Result<()> {
    let content = fs::read_to_string("src/day3/list.txt")?;


    let grid: Vec<Vec<char>> = content.lines().map(
        |line| {
            line.chars().filter(|c| *c == '#' || *c == '.').collect()
        }
    ).collect();

    let mut number_of_valid_trees = 0;
    for line in 0..grid.len()-1 {
        for tree in 0..grid.get(line).expect("_").len() {
            match grid.get(line).unwrap().get(tree).unwrap() {
                '#' => {
                    for i in 1..grid.get(line).unwrap().len()-tree {
                        if line+i >= grid.len() {
                            continue;
                        }
                        if *grid.get(line).unwrap().get(tree + i).unwrap() == '#' &&
                            *grid.get(line+i).unwrap().get(tree).unwrap() == '#' &&
                            *grid.get(line+i).unwrap().get(tree+i).unwrap() == '#' {
                                number_of_valid_trees += 1;
                            }
                    }
                },
                _ => {continue;}
            }
        }
    }

    println!("{:?}", grid);
    println!("{}", number_of_valid_trees);

    Ok(())
}
