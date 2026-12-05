use std::io;
mod day1;
mod day2;
mod oldadvent;
mod day3;
mod day4;
mod day5;

use crate::day5::part2::solve;

fn main() -> io::Result<()> {
    solve();
    Ok(())
}
