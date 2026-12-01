use aoc2026::{parse_u64, read_input};
use core::fmt::Display;
use std::collections::HashMap;

fn get_ordered_counts(input: &str) -> Vec<(u64, u64)> {
    let numbers = parse_u64(input);

    let mut map: HashMap<u64, u64> = HashMap::new();

    for number in numbers {
        *map.entry(number).or_default() += 1;
    }

    let mut counts: Vec<_> = map.into_iter().collect();
    counts.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    counts
}

fn part1(input: &str) -> impl Display {
    let mut counts = get_ordered_counts(input);
    counts.truncate(3);

    counts[0].0 * counts[1].0 * counts[2].0
}

fn part2(input: &str) -> impl Display {
    let mut counts = get_ordered_counts(input);
    let last_three = counts.get(counts.len() - 3..).expect("need at least 3 values");

    last_three[0].0 * last_three[1].0 * last_three[2].0
}

fn main() {
    let input = read_input(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
