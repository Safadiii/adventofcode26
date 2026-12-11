# Advent of Code 2024/2025 — Approach Summary

Each day's solution maps to specific Rust concepts and smart solutions. This document summarizes the key approach for each completed day.

---

## Day 1: Hash Mapping & Counting
**Part 1 — Frequency Counter**
- **Concept**: `HashMap<u32, u32>` for frequency counting
- **Smart solution**: Parse input, count occurrences with `entry().and_modify()`, then take top 3 by frequency and multiply
- **Key learning**: HashMap for aggregation, `sort_by()` for ranking, `product()` for final computation
- **Part 2 — Top-3 Product**: Same structure but sort ascending instead of descending; multiply top 3 frequencies

## Day 2: Sequence Navigation
**Part 1 — Circular Position Tracking**
- **Concept**: Circular sequence navigation with modulo arithmetic
- **Smart solution**: Track `curr_index` in "roygbv" sequence; compute move steps per character; use `find()` to locate char position; modular arithmetic for wrap-around
- **Key learning**: `String::find()` for lookup, `%` operator for circular behavior, accumulating steps with conditional logic

**Part 2 — Greedy Largest-Distance First**
- **Concept**: Greedy algorithm with HashMap tracking
- **Smart solution**: Build frequency HashMap of input characters; at each step, pick the unused character with the largest circular distance; track which characters have been used via final_string length
- **Key learning**: Greedy selection strategy, HashMap for count tracking, while-loop until all characters used

## Day 3: Tree Counting on Grid
**Part 1 & 2 — Slope Traversal**
- **Concept**: 2D grid traversal with slope patterns
- **Smart solution**: Read grid as `Vec<Vec<char>>`; for each row, move right by slope amount (wrapping via modulo); check if position contains `#`; Part 2 multiplies results across multiple slopes (right 1,3 / down 1 / right 3,1 / down 1, etc.)
- **Key learning**: 2D vector indexing, modulo wrap-around (`tree % row_len`), nested loop traversal, multiplication of results

## Day 4: Pattern Detection
**Part 1 — Prefix-Based Decryption**
- **Concept**: Pattern detection with modular prefix tracking
- **Smart solution**: For each line, try prefix lengths 1..=line.length(); use `bytes.iter().enumerate().all()` to validate that `idx % len` positions consistently map to the same character; once valid prefix found, reconstruct the decrypted string
- **Key learning**: `idx % len` modular indexing, `all()` short-circuit validation, `vec![b'?'; len]` placeholder array, `String::from_utf8()` reconstruction

**Part 2 — Full Strip Whitespace**
- **Concept**: Strip all whitespace for simpler pattern matching
- **Smart solution**: `contents.retain(|c| !c.is_whitespace())` to remove all spaces/newlines; then apply the same prefix-detection logic as Part 1 on the compacted input
- **Key learning**: Iterator `retain()` filter, whitespace removal preprocessing

## Day 5: Action Simulation with HashSet
**Part 1 — Bounded State Exploration (3 steps)**
- **Concept**: State simulation with HashSet deduplication
- **Smart solution**: Start from value 0; for each of 3 presses, apply all actions from the input to all current values; collect new values in HashSet to avoid duplicates; fold across 3 iterations; sum all reachable numbers
- **Key learning**: `fold()` for iteration, HashSet for deduplication, closure-based state expansion, `apply_actions()` function for action composition

**Part 2 — Extended Simulation with Guard (40 steps)**
- **Concept**: Same as Part 1 but with optimization guard + 40 iterations
- **Smart solution**: Identical structure to Part 1 but with `max_presses = 40`; added guard in `apply_actions_modified()`: if `curr_value > 9999` return the old value (prevents explosion); this makes the 40-iteration simulation tractable
- **Key learning**: Problem-specific optimization guard, scaling same pattern with constraint

## Day 8: Password Generation from Seed
**Part 1 — Iterative Partitioning**
- **Concept**: Seed-based password generation with string partitioning
- **Smart solution**: Read seed + start position + length; iteratively partition the seed string (`seed[n..2*n+1]`), reverse each partition, and append to seed; repeat until seed is long enough; then extract the password substring
- **Key learning**: String slicing `&seed[n..2*n+1]`, `chars().rev()` reversal, `extend()` for string mutation, iterative growth algorithm

**Part 2 — Large-Step Password with Char At**
- **Concept**: U128-based password generation with efficient char lookup
- **Smart solution**: Add 100000000000000 to the start position; generate password by indexing directly into the seed using the `char_at()` function; `char_at()` computes the effective position by understanding the partitioning pattern's periodicity, avoiding the iterative loop from Part 1
- **Key learning**: U128 arithmetic, direct indexing, mathematical analysis of pattern periodicity, function optimization

## Day 11: Accumulator/Instruction Parsing
**Part 1 — Linear Accumulator Execution**
- **Concept**: Parse and execute accumulator instructions with conditional branching
- **Smart solution**: Parse `acc + N` or `acc - N` operations; parse optional `if > N` or `if < N` conditions; execute linearly starting from register 498; output final register value
- **Key learning**: String parsing with `split_once()`, `Option<Comparison>` for conditional, `match` on condition to decide whether to execute operation

**Part 2 — Interval-Based Range Analysis**
- **Concept**: Symbolic execution using intervals instead of concrete values
- **Smart solution**: Instead of running 2026 instructions concretely, track intervals `[start, end]` of possible register values; use BTreeMap event sweep to merge overlapping intervals; this avoids exponential state explosion and computes the answer in O(n log n) time
- **Key learning**: Interval arithmetic, BTreeMap event sweep pattern, `events.entry().or_insert() += count` delta tracking, `count` tracking for coverage

---

## Core Concepts Across All Days

| Concept | Days Used |
|---------|-----------|
| **HashMap** | Day 1, Day 2, Day 5 |
| **Vec/Array indexing** | Day 3, Day 8 |
| **Modular arithmetic** | Day 1 (%), Day 2 (circular), Day 4 (idx % len) |
| **String parsing** | Day 4 (prefix), Day 11 (instruction parsing) |
| **Iterator patterns** | Day 1 (split/for_each), Day 2, Day 5 (fold), Day 11 (lines) |
| **Conditional logic** | Day 2 (if check), Day 11 (if condition) |
| **Optimization guards** | Day 5 (9999 limit), Day 8 (char_at function) |
| **Pattern recognition** | Day 4 (prefix detection) |

---

## Poker Engine Integration Notes

These AOC concepts directly map to the poker engine at `/Users/safadi/Desktop/Poker/poker-engine/`:

- **HashMap frequency counting** → Card frequency tracking, hand pattern detection
- **Modular arithmetic** → Card rank/wrap-around, modulo-based evaluations
- **Iterator/fold patterns** → Monte Carlo simulation loops, equity calculation
- **Interval tracking** → CFRM regrets ranges, hand range analysis
- **Greedy selection** → Bot decision heuristics
- **State deduplication** → Monte Carlo round tracking, avoiding duplicate simulations

The AOC work is building Rust fluency that can be applied to the poker engine's Monte Carlo and CFRM implementations.
