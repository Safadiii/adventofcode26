use std::io;
mod day1;
mod day2;
mod oldadvent;
mod day3;
mod day4;
mod day5;
mod day6;
mod day8;


use crate::day8::part2::solve;

fn main() -> io::Result<()> {
    solve();
    Ok(())
}
