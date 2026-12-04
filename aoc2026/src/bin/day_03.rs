use aoc2026::{grid, read_input};
use core::fmt::Display;

fn is_tree(c: char) -> bool {
    c == '#'
}

fn checked_is_tree(grid: &[Vec<char>], i: usize, j: usize) -> bool {
    if grid.len() > i && grid[0].len() > j {
        is_tree(grid[i][j])
    } else {
        false
    }
}

fn is_square(grid: &[Vec<char>], i: usize, j: usize, n: usize) -> bool {
    if i + n >= grid.len() || j + n >= grid[0].len() {
        return false;
    }

    is_tree(grid[i][j])
        && is_tree(grid[i][j + n])
        && is_tree(grid[i + n][j])
        && is_tree(grid[i + n][j + n])
}

fn is_rotated_square(grid: &[Vec<char>], i: usize, j: usize, l: usize, m: usize) -> bool {
    let p2_i = i + l;
    let p3_i = (i + l).checked_sub(m);
    let p4_i = i.checked_sub(m);

    match (p3_i, p4_i) {
        (Some(p3_i), Some(p4_i)) => {
            checked_is_tree(grid, i, j)
                && checked_is_tree(grid, p2_i, j + m)
                && checked_is_tree(grid, p3_i, j + m + l)
                && checked_is_tree(grid, p4_i, j + l)
        }
        _ => false,
    }
}

fn part1(input: &str) -> impl Display {
    let grid = grid(input);
    let mut res = 0;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if is_tree(grid[i][j]) {
                for l in 1..(grid[i].len() - j) {
                    if is_square(&grid, i, j, l) {
                        res += 1;
                    }
                }
            }
        }
    }
    res
}

fn part2(input: &str) -> impl Display {
    let grid = grid(input);
    let mut res = 0;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if is_tree(grid[i][j]) {
                for l in 0..(grid.len() - i) {
                    for m in 1..(grid[i].len() - j) {
                        if is_rotated_square(&grid, i, j, l, m) {
                            res += 1;
                        }
                    }
                }
            }
        }
    }
    res
}

fn main() {
    let input = read_input(3);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
