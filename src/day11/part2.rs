use std::{fs, io, time::Instant};

use crate::day11::utils::{
    Accumulator,
    Interval,
    parse_line,
    parse_accumulator_interval,
    merge_intervals,
};

pub fn solve() -> io::Result<()> {
    let timer = Instant::now();

    let content = fs::read_to_string("src/day11/input.txt")?;
    let lines = content.lines();

    let mut acc_vec: Vec<Accumulator> = vec![];

    for line in lines {
        if !line.trim().is_empty() {
            let x = parse_line(line, 2026);
            acc_vec.push(x);
        }
    }

    let start: i128 = -1_000_000_000_000_000_000;
    let end: i128 = 1_000_000_000_000_000_001;

    let total_ids = end - start;

    let mut intervals = vec![Interval {
        start,
        end,
        count: 1,
    }];

    for acc in &acc_vec {
        let mut next = Vec::with_capacity(intervals.len() * 2);

        for interval in intervals {
            parse_accumulator_interval(
                acc,
                interval,
                &mut next,
            );
        }

        intervals = merge_intervals(next);


        // Verify that all original IDs remain accounted for.
        debug_assert_eq!(
            intervals.iter()
                .map(|i| (i.end - i.start) * i.count)
                .sum::<i128>(),
            total_ids
        );
    }

    let n_ids: i128 = intervals
        .iter()
        .filter(|i| i.start <= 2026 && 2026 < i.end)
        .map(|i| i.count)
        .sum();

    println!("Valid IDs: {}", n_ids);
    println!("Maximum intervals: {}", total_ids);
    println!("Final intervals: {}", intervals.len());
    println!("Execution time: {:?}", timer.elapsed());

    Ok(())
}