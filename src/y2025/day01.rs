use std::fs;

// Relative to where you run cargo from (the `aoc/` folder).
const INPUT: &str = "input/2025/day01.txt";

/// Core puzzle logic. Separated from file I/O so we can unit-test it
/// without touching the filesystem.
///
/// `rotations` is a slice of `&str`, e.g. `&["L68", "R48", ...]`.
fn count_zero_lands(rotations: &[&str]) -> u32 {
    // `mut` = mutable (reassignable). Without it, `let dial = 50;` would be
    // immutable and reassigning would be a compile error.
    let mut dial: u32 = 50;   // dial starts at 50
    let mut count: u32 = 0;   // how many times we land on 0

    for line in rotations {
        // First character is the direction: 'L' or 'R'.
        // `.chars().next()` returns an Option<char>; `.unwrap()` takes the
        // value (the input guarantees a first char exists).
        let dir = line.chars().next().unwrap();

        // The rest of the line is the distance. `line[1..]` slices off the
        // first character (works because the input is ASCII). `.parse()`
        // turns the text into a number. We reduce % 100 to normalize it.
        // Annotate the parse *target* type here: parse INTO a u32.
        let dist: u32 = line[1..].parse::<u32>().unwrap() % 100;

        // Advance the dial. `match` is like a switch, and the compiler checks
        // that every case is handled.
        dial = match dir {
            'R' => (dial + dist) % 100,
            'L' => (dial + (100 - dist)) % 100,  // left = right by (100 - d)
            _ => panic!("unexpected direction in {line:?}"),
        };

        // Did we end up on 0 after this rotation?
        if dial == 0 {
            count += 1;
        }
    }

    count
}

pub fn run() {
    // Read the whole input file into a String.
    let data = fs::read_to_string(INPUT).expect("could not read input file");

    // Collect the non-blank lines into a Vec<&str>.
    let rotations: Vec<&str> = data
        .lines()
        .filter(|l| !l.trim().is_empty())
        .collect();

    let answer = count_zero_lands(&rotations);
    println!("Day 1: password = {answer}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_puzzle_example() {
        let sample = [
            "L68", "L30", "R48", "L5", "R60",
            "L55", "L1", "L99", "R14", "L82",
        ];
        // The puzzle states the answer for this input is 3.
        assert_eq!(count_zero_lands(&sample), 3);
    }
}
