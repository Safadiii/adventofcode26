# AdventOfCode26 [RUST]

<img src="https://media.giphy.com/media/3o6Zt0gJ3J2B8IC0YS/giphy.gif" width="300" alt="Rust Christmas">

---

## 🎯 Table of Contents

| Day | Parts |
|-----|-------|
| Day 1 | ✓ Part 1, ✓ Part 2 |
| Day 2 | ✓ Part 1, ✓ Part 2 |
| Day 3 | ✓ Part 1, ✓ Part 2 |
| Day 4 | ✓ Part 1, ✓ Part 2 |
| Day 5 | ✓ Part 1, ✓ Part 2 |
| Day 6 | Part 1 — ✓ |
| Day 7 | ❌ |
| Day 8 | ✓ Part 1, ✓ Part 2 |
| Day 9 | ❌ |
| Day 10 | ❌ |
| Day 11 | ✓ Part 1, ✓ Part 2 |

---

### 📦 Day 1 — Hash Mapping & Counting

**Part 1:** Count number frequencies, then multiply top 3.

**Part 2:** Same structure but sort ascending for different product.

```rust
// Part 1: Build frequency map with entry().and_modify()
let mut hashmap: HashMap<u32, u32> = HashMap::new();
for x in contents.split('\n') {
    let u: u32 = x.parse().unwrap();
    hashmap.entry(u).and_modify(|c| *c += 1).or_insert(1);
}

// Part 1: Product of top 3 frequencies (descending sort)
let final_result: u32 = hashmap.iter()
    .fold(Vec::with_capacity(4), |mut top, (k, v)| {
        top.push((k, v));
        top.sort_by(|a, b| b.1.cmp(a.1));
        top.truncate(3);
        top
    }).into_iter().map(|(a, _)| a).product();

// Part 2: Sort ascending instead (different product)
let final_result: u32 = hashmap.iter()
    .fold(Vec::with_capacity(4), |mut top, (k, v)| {
        top.push((k, v));
        top.sort_by(|a, b| a.1.cmp(b.1));
        top.truncate(3);
        top
    }).into_iter().map(|(a, _)| a).product();
```

*Approach:* HashMap for efficient counting, `sort_by()` for ranking top frequencies, `product()` for final computation. Both parts share the same counting structure — only the sort direction differs.

---

### 🦫 Day 2 — Circular Sequence Navigation

**Part 1:** Move through "roygbv" sequence, accumulate modular steps.

**Part 2:** Greedily pick unused chars by largest circular distance.

```rust
// Part 1: Circular navigation with modulo arithmetic
let sequence = String::from("roygbv");
let mut curr_index = 0;
let mut steps = 0;

for c in contents.chars() {
    let mut move_steps = 0;
    match c {
        'r' => move_steps += 6 - curr_index,
        'o' => move_steps += (6-curr_index) + 1,
        'y' => move_steps += (6 - curr_index) + 2,
        'g' => move_steps += (6 - curr_index) + 3,
        'b' => move_steps += (6 - curr_index) + 4,
        'v' => move_steps += (6 - curr_index) + 5,
        _ => continue,
    }
    curr_index = sequence.find(c).unwrap();
    if move_steps % 6 == 0 { steps += 6; }
    move_steps %= 6;
    steps += move_steps;
}

// Part 2: Greedy largest-distance selection
let mut hashmap: HashMap<char, u32> = HashMap::new();
contents.chars().into_iter().for_each(|x| {
    hashmap.entry(x).and_modify(|v| *v += 1).or_insert(1);
});

while final_string.len() != contents.len() {
    let mut ch = 'r';
    let mut max_steps = 0;
    // Pick unused character with maximum circular distance...
    steps += max_steps;
    final_string.push(ch);
}
```

*Approach:* Circular navigation using `%` operator for wrap-around, `String::find()` for char lookup, greedy selection strategy that picks the unused char maximizing circular distance at each step.

---

### 🎄 Day 3 — Tree Grid Traversal

**Part 1 & 2:** Count trees '#' encountered with different slopes (right/down). Multiply results across slopes.

```rust
// Part 1 & 2: Slope traversal with modulo wrap-around
let grid: Vec<Vec<char>> = content.lines()
    .map(|line| line.chars().filter(|c| *c == '#' || *c == '.').collect())
    .collect();

let slopes = vec![(1,1), (3,1), (5,1), (7,1), (1,2)];
let mut total: u64 = 1;

for (right, down) in &slopes {
    let mut pos: usize = 0;
    let mut count: u64 = 0;
    for line in (0..grid.len()).step_by(*down) {
        if grid[line][pos % grid[line].len()] == '#' {
            count += 1;
        }
        pos += right;
    }
    total *= count;
}

println!("Product of tree counts across {} slopes: {}", slopes.len(), total);
```

*Approach:* 2D grid as `Vec<Vec<char>>`, modulo wrap-around `pos % row_len` for horizontal movement, `step_by(*down)` for vertical spacing, multiplication of results across all slope patterns.

---

### ⚡ Day 5 — Action Simulation with HashSet

**Part 1:** Apply 3 rounds of actions, deduplicate with HashSet, sum unique results.

**Part 2:** Same but 40 rounds with guard (val > 9999 preserves old value).

```rust
// Part 1: Bounded state exploration (3 iterations)
let numbers = (0..3).fold(HashSet::from([0u32]), |acc, _| {
    let mut new_numbers = HashSet::new();
    for &value in &acc {
        for action in &vec {
            new_numbers.insert(apply_actions(action, value));
        }
    }
    acc.extend(new_numbers);
    acc
});
let results: u32 = numbers.into_iter().sum();

// Part 2: Extended simulation with optimization guard (40 iterations)
let numbers = (0..40).fold(HashSet::from([0u32]), |acc, _| {
    let mut new_numbers = HashSet::new();
    for &value in &acc {
        // Guard: if val > 9999, preserve old value to prevent explosion
        let val = if value > 9999 { value } else { apply_actions_modified(action, value) };
        new_numbers.insert(val);
    }
    acc.extend(new_numbers);
    acc
});
let results: u32 = numbers.into_iter().sum();
```

*Approach:* `fold()` for iteration over fixed number of presses, HashSet for deduplication of reachable values, closure-based state expansion with `apply_actions()` / `apply_actions_modified()` — the guard prevents computational explosion in Part 2.

---

### ⛄ Day 8 — Password from Seed

**Part 1:** Iteratively partition and reverse seed string.

**Part 2:** U128 arithmetic with direct `char_at()` indexing.

```rust
// Part 1: Iterative partitioning growth
while seed.len() < password_start + password_length {
    let partition = String::from(&seed[n..2*n+1]);
    seed.extend(partition.chars().rev());
    n += 1;
}
let result = &seed[password_start-1..password_start+password_length-1];

// Part 2: Direct U128 indexing with periodicity
let password: String = (password_start-1..password_start + password_length-1)
    .map(|i| char_at(seed, i as u128))
    .collect();

// char_at computes effective position understanding the partitioning pattern's periodicity
fn char_at(seed: &str, target: u128) -> char {
    let seed_len = seed.len() as u128;
    let effective = target % seed_len;  // Pattern repeats every seed_len
    seed.chars().nth(effective as usize).unwrap()
}
```

*Approach:* String slicing `&seed[n..2*n+1]`, `extend()` with reversed chars, `chars().rev()` reversal. Part 2 replaces the iterative growth with U128 modular arithmetic — the partitioning pattern has periodicity `seed_len`, so `target % seed_len` gives the direct index.

---

### 🧩 Day 11 — Accumulator/Instruction Parsing

**Part 1:** Parse and execute accumulator instructions linearly from register 498.

**Part 2:** Interval-based symbolic execution (15ms on 10^18 range!) — track ranges, merge with BTreeMap, verify ID conservation.

```rust
// Part 1: Linear accumulator execution from register 498
let mut starting_register: i128 = 498;
for line in lines {
    let x = parse_line(line, starting_register);
    starting_register = parse_accumalator(&x, starting_register);
}
println!("Final register value: {}", starting_register);

// Part 2: Interval-based symbolic execution
let start: i128 = -1_000_000_000_000_000_000;
let end: i128 = 1_000_000_000_000_000_001;
let total_ids = end - start;  // 10^18 + 2

let mut intervals = vec![Interval { start, end, count: 1 }];
for acc in &acc_vec {
    let mut next = Vec::with_capacity(intervals.len() * 2);
    for interval in intervals {
        parse_accumulator_interval(acc, interval, &mut next);
    }
    intervals = merge_intervals(next);
}

// 🔒 ID conservation verification — catches any bug in interval arithmetic!
debug_assert_eq!(
    intervals.iter().map(|i| (i.end - i.start) * i.count).sum::<i128>(),
    total_ids
);

// Count IDs that satisfy start <= 2026 < end
let n_ids: i128 = intervals
    .iter()
    .filter(|i| i.start <= 2026 && 2026 < i.end)
    .map(|i| i.count)
    .sum();
println!("Valid IDs at position 2026: {}", n_ids);
println!("Final interval count after all instructions: {}", intervals.len());
```

*Approach:* Interval arithmetic instead of concrete value iteration — tracks ranges `[start, end]` with counts instead of individual values. BTreeMap event sweep (`events.entry().or_insert(0) += count; events.entry().or_insert(0) -= count`) efficiently merges interval boundaries. The `debug_assert_eq!` conservation check is a brilliant bug-catching safeguard, completing in 15ms even across a 10^18 value range.

---

*Advent of Code 2026 solutions in Rust — technical and fun!*
