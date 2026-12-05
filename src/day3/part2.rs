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
                        //normal grid aligned square
                        if *grid.get(line).unwrap().get(tree + i).unwrap() == '#' &&
                            *grid.get(line+i).unwrap().get(tree).unwrap() == '#' &&
                            *grid.get(line+i).unwrap().get(tree+i).unwrap() == '#' {
                                number_of_valid_trees += 1;
                            }
                    }
                    if line+1 >= grid.len() {
                        continue;
                    }
                    for x in line+1..grid.len() {
                        for y in tree+1..grid[x].len() {
                            match grid[x][y] {
                                '#' => {
                                    let a: isize = x as isize - line as isize;
                                    let b: isize = y as isize - tree as isize;

                                    let p3 = (line as isize - b, tree as isize + a);
                                    let p4 = (x as isize - b, y as isize + a);


                                    if p3.0 < 0 || p3.0 >= grid.len() as isize || p3.1 < 0 || p3.1 >= grid[p3.0 as usize].len() as isize
                                     || p4.0 < 0 || p4.0 >= grid.len() as isize || p4.1 < 0 || p4.1 >= grid[p4.0 as usize].len() as isize {
                                        continue;
                                    }

                                    if grid[p3.0 as usize][p3.1 as usize] == '#' && grid[p4.0 as usize][p4.1 as usize] == '#' {
                                        number_of_valid_trees += 1;
                                    }
                                },  
                                _ => {
                                    continue;
                                }
                            }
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
