use std::char;

/// # Panics
/// Panics if cant find input for the specified day
pub fn read_input(day: u8) -> String {
    std::fs::read_to_string(format!("inputs/day_{day:02}.txt"))
        .unwrap_or_else(|_| panic!("missing input for day {day}"))
        .trim_end()
        .to_string()
}

/// Returns an Iterator over the lines of the input
pub fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines().map(str::trim).filter(|l| !l.is_empty())
}

/// Returns an Iterator over the lines of the input and parsed into T (panics if parse fails)
pub fn parse_lines<T: core::str::FromStr>(input: &str) -> impl Iterator<Item = T> + '_
where
    T::Err: core::fmt::Debug,
{
    lines(input).map(|l| l.parse().expect("failed to parse line"))
}

/// Returns an Iterator over the lines of the input and parsed as u64
/// Note: Each line should only be 1 u64, panics if parse fails
pub fn parse_u64(input: &str) -> impl Iterator<Item = u64> + '_
{
    lines(input).map(|l| l.parse().expect("failed to parse line"))
}

pub fn grid(input: &str) -> Vec<Vec<char>> {
    let mut out = vec![];
    for line in lines(input) {
        out.push(line.chars().collect());
    }
    out
}
