use std::io;
mod day1;
mod day2;
mod oldadvent;

use crate::day2::part2;

fn main() -> io::Result<()> {
    part2::part2();
    Ok(())
}
