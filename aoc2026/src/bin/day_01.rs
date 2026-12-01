use aoc2026::{parse_u64, read_input};
use core::fmt::Display;
use std::collections::HashMap;

fn part1(input: &str) -> impl Display {
    let numbers = parse_u64(input);

    let mut map: HashMap<u64, u64> = HashMap::new();

    for number in numbers {
        *map.entry(number).or_default() += 1;
    }

    let mut counts: Vec<_> = map.into_iter().collect();
    counts.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    counts.truncate(3);

    counts[0].0 * counts[1].0 * counts[2].0
}

fn part2(_input: &str) -> impl Display {
    "TODO"
}

fn main() {
    let input = read_input(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
