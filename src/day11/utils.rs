use std::collections::BTreeMap;


use crate::day11::utils::Operation::{Addition, Subtraction};

#[derive(Debug, Copy, Clone)]
pub struct Accumulator {
    condition: Option<Comparison>,
    operation: Operation,
    register: i128
}

#[derive(Debug, Clone, Copy)]
pub struct Interval {
    pub start: i128,
    pub end: i128,
    pub count: i128,
}

#[derive(Debug, Copy, Clone)]
pub enum Operation {
    Addition(i128),
    Subtraction(i128)
}
#[derive(Debug, Clone, Copy)]
pub enum Comparison {
    Less(i128),
    Greater(i128),
}

pub fn parse_line(line: &str, register: i128) -> Accumulator {
    let mut comparison: Option<Comparison> = None;
    let mut line = line;

    if line.contains("if") {
        let mut iter = line.split_once("if").unwrap().1.strip_prefix(" acc ").unwrap()
            .split_whitespace();

        let comp_string = iter.next().unwrap();
        let number: i128 = iter.next().unwrap().parse().unwrap();

        if comp_string == ">" {
            comparison = Some(Comparison::Greater(number));
        } else {
            comparison = Some(Comparison::Less(number));
        }
        line = line.split_once("if").unwrap().0.trim();
    }

    if line.contains("+") {
        let number: i128 = line.strip_prefix("acc = acc + ").unwrap().parse().unwrap();
        return Accumulator { condition: comparison, register: register, operation: Addition(number) }
    } else {
        let number_str = line.strip_suffix(" - acc").unwrap().split_once(" = ").unwrap().1;

        let number: i128 = match number_str.contains("-") {
            true => {
                let number_x: i128 = number_str.strip_prefix("-").unwrap().parse().unwrap();
                number_x * -1
            },
            false => {
                number_str.parse().unwrap()
            }
        };
        return Accumulator { condition:  comparison, operation: Subtraction(number), register: register }
    }
}

pub fn parse_accumalator(acc: &Accumulator, starting_register: i128) -> i128 {
    match acc.condition {
        None => {
            perform_operation(acc.operation, starting_register)
        },
        Some(Comparison::Greater(x)) => {
            if starting_register > x {
                perform_operation(acc.operation, starting_register)
            } else {
                starting_register
            }
        },
        Some(Comparison::Less(x)) => {
            if starting_register < x {
                perform_operation(acc.operation, starting_register)
            } else {
                starting_register
            }
        }
    }
}

pub fn reverse_accumulator(
    acc: &Accumulator,
    register: i128,
) -> Vec<i128> {
    let reversed = match acc.operation {
        Operation::Addition(n) => register - n,
        Operation::Subtraction(n) => n - register,
    };

    vec![register, reversed]
        .into_iter()
        .filter(|&candidate| {
            parse_accumalator(acc, candidate) == register
        })
        .collect()
}

fn perform_operation(op: Operation, register: i128) -> i128 {
    match op {
        Operation::Addition(x) => x +register,
        Operation::Subtraction(x) => x - register,
    }
}

fn perform_interval_operation(
    op: Operation,
    interval: Interval,
) -> Interval {
    match op {
        Operation::Addition(x) => Interval {
            start: interval.start + x,
            end: interval.end + x,
            count: interval.count,
        },

        Operation::Subtraction(x) => Interval {
            start: x - interval.end + 1,
            end: x - interval.start + 1,
            count: interval.count,
        },
    }
}

pub fn parse_accumulator_interval(
    acc: &Accumulator,
    interval: Interval,
    output: &mut Vec<Interval>,
) {
    let (cut, apply_left) = match acc.condition {
        None => {
            output.push(
                perform_interval_operation(acc.operation, interval)
            );
            return;
        }

        Some(Comparison::Less(x)) => (x, true),

        Some(Comparison::Greater(x)) => (x + 1, false),
    };

    let cut = cut.clamp(interval.start, interval.end);

    let left = Interval {
        start: interval.start,
        end: cut,
        count: interval.count,
    };

    let right = Interval {
        start: cut,
        end: interval.end,
        count: interval.count,
    };

    if left.start < left.end {
        output.push(if apply_left {
            perform_interval_operation(acc.operation, left)
        } else {
            left
        });
    }

    if right.start < right.end {
        output.push(if !apply_left {
            perform_interval_operation(acc.operation, right)
        } else {
            right
        });
    }
}

pub fn merge_intervals(intervals: Vec<Interval>) -> Vec<Interval> {
    let mut events: BTreeMap<i128, i128> = BTreeMap::new();

    for interval in intervals {
        *events.entry(interval.start).or_insert(0) += interval.count;
        *events.entry(interval.end).or_insert(0) -= interval.count;
    }

    let mut merged = Vec::new();
    let mut count = 0;
    let mut previous: Option<i128> = None;

    for (position, change) in events {
        if change == 0 {
            continue;
        }

        if let Some(start) = previous {
            if count > 0 && start < position {
                merged.push(Interval {
                    start,
                    end: position,
                    count,
                });
            }
        }

        count += change;
        previous = Some(position);
    }

    debug_assert_eq!(count, 0);

    merged
}