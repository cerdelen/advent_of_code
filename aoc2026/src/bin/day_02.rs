use aoc2026::read_input;
use core::fmt::Display;
use std::vec;

const RED: u8 = 0;
const ORANGE: u8 = 1;
const YELLOW: u8 = 2;
const GREEN: u8 = 3;
const BLUE: u8 = 4;
const VIOLET: u8 = 5;

fn part1(input: &str) -> impl Display {
    let mut current = 0u8;
    let mut total = 0u64;

    for c in input.chars() {
        let next_ind = match c {
            'r' => RED,
            'o' => ORANGE,
            'y' => YELLOW,
            'g' => GREEN,
            'b' => BLUE,
            'v' => VIOLET,
            other => panic!("unexpected char {other:?}"),
        };
        let mut steps = next_ind as i16 - current as i16;
        if steps <= 0 { steps += 6; }
        total += steps as u64;
        current = next_ind;
    }

    total
}

fn part2(input: &str) -> impl Display {
    let mut v = [0u64;6];
    for c in input.chars() {
        let colour_ind = match c {
            'r' => RED,
            'o' => ORANGE,
            'y' => YELLOW,
            'g' => GREEN,
            'b' => BLUE,
            'v' => VIOLET,
            other => panic!("unexpected char {other:?}"),
        };
        v[colour_ind as usize] += 1;
    }

    let mut result = 6u64 * v[RED as usize];
    let mut curr_colour = RED;

    for ind in (ORANGE..=VIOLET).rev() {
        if v[ind as usize] > 0 {
            let mut steps = ind as i16 - curr_colour as i16;
            if steps <= 0 { steps += 6; }
            result += steps as u64;
            result += 6 * (v[ind as usize] - 1);
            curr_colour = ind;
        }
    }

    result
}

fn main() {
    let input = read_input(2);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
