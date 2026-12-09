use std::{io, fs};
use std::collections::{HashMap, HashSet};

pub fn solve() -> io::Result<()> {
    let input = fs::read_to_string("src/day6/list.txt")?;

    let mut points: HashMap<String, Vec<String>> = HashMap::new();

    for line in input.lines() {
        let (left, right) = line.split_once('-').unwrap();
        let left = left.trim();

        for neighbor in right.split(',').map(str::trim) {
            points.entry(left.to_string())
                .or_default()
                .push(neighbor.to_string());

            points.entry(neighbor.to_string())
                .or_default()
                .push(left.to_string());
        }
    }

    let mut map: HashMap<String, Vec<String>> = points.clone();
    let mut width = map.len().isqrt();

    while width > 1 {
        let removed_values: HashSet<String> = map.iter().filter(|(_, neighbours)| neighbours.len() <= 3).map(|(point, _)| point.clone()).collect();

        map.retain(|point, _| !removed_values.contains(point));

        for entry in map.values_mut() {
            entry.retain(|neighbour| !removed_values.contains(neighbour));
        }

        width -= 2;
    }

    println!("{:?}", map);

   

    // for (point, edges) in &entries {
    //     println!("{} -> {:?}", point, edges);
    // }

    Ok(())
}

fn part2() -> io::Result<()> {
    let content = fs::read_to_string("src/day6/list.txt")?;

    let mut points: HashMap<u32, (u32, u32)> = HashMap::new();

    points.insert(1, (47, 30));
    points.insert(2, (29, 59));
    points.insert(3, (56, 35));

    let len = content.len();

    let mut grid = vec![vec![None; len.isqrt()]; len.isqrt()];

    grid[47][30] = Some(1);
    grid[29][59] = Some(2);
    grid[56][35] = Some(3);

    for line in content.lines() {

    }
    
    Ok(())
}