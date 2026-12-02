use std::fs;

// Relative to where you run cargo from (the `aoc/` folder).
const INPUT: &str = "input/2025/day02.txt";

// A product ID is invalid if its decimal digits are a single block repeated.
// Part 1: the block is repeated EXACTLY twice  (55, 6464, 123123).
// Part 2: the block is repeated AT LEAST twice (adds 111, 999, 131313, ...).
//
// The input has no leading zeroes, and since we iterate real integers we
// never *produce* a leading-zero form, so that edge case takes care of itself.

/// Part 1 predicate: is `n` made of a digit block repeated exactly twice?
fn is_invalid_p1(n: u64) -> bool {
    unimplemented!("day 02 part 1: is `n` two identical halves?")
}

/// Part 2 predicate: is `n` made of a digit block repeated at least twice?
fn is_invalid_p2(n: u64) -> bool {
    unimplemented!("day 02 part 2: is `n` a repeated block (>= 2 times)?")
}

/// Parse one line of the form `a-b,a-b,...` into a list of `(start, end)`
/// ranges (both endpoints inclusive).
fn parse_ranges(line: &str) -> Vec<(u64, u64)> {
    line.split(',').map(|s|         
        {
            let(a,b) = s.split_once('-').unwrap();
            (a.parse::<u64>().unwrap(),b.parse::<u64>().unwrap())
        }).collect()
}

/// Sum every invalid ID found inside `ranges`, where "invalid" is decided by
/// `is_invalid`. One shared loop for both parts.
fn sum_invalid(ranges: &[(u64, u64)], is_invalid: impl Fn(u64) -> bool) -> u64 {
    unimplemented!("day 02: iterate each range end-to-start and sum the hits")
}

pub fn run() {
    // Read the whole input file into a String.
    let data = fs::read_to_string(INPUT).expect("could not read input file");

    // The whole input is a single long line of ranges (wrapped for display
    // only on the puzzle page).
    let line = data
        .lines()
        .find(|l| !l.trim().is_empty())
        .expect("empty input");

    let ranges = parse_ranges(line);

    let part1 = sum_invalid(&ranges, is_invalid_p1);
    let part2 = sum_invalid(&ranges, is_invalid_p2);

    println!("Day 2 part 1: password = {part1}");
    println!("Day 2 part 2: password = {part2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    // The example from the puzzle statement (a single long line of ranges).
    const PUZZLE_EXAMPLE: &str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

    // ---- part 1: a digit block repeated EXACTLY twice ----

    #[test]
    fn p1_invalid() {
        for n in [11u64, 22, 55, 99, 1010, 6464, 123123, 222222, 446446, 38593859, 1188511885] {
            assert!(is_invalid_p1(n), "{n} should be invalid (part 1)");
        }
    }

    #[test]
    fn p1_valid() {
        // Note: 565656 is "56" x3, so it is NOT "exactly twice" (its halves
        // are "565" and "656"). 111 / 999 / 824824824 / 2121212121 repeat
        // 3+ times or have an odd length, so they are part-2 only.
        for n in [5u64, 12, 242, 101, 111, 999, 1000, 1001, 565656, 824824824, 2121212121] {
            assert!(!is_invalid_p1(n), "{n} should be valid (part 1)");
        }
    }

    // ---- part 2: a digit block repeated AT LEAST twice ----

    #[test]
    fn p2_invalid() {
        for n in [
            11u64, 22, 55, 99, 111, 999, 1010, 6464, 121212, 123123, 131313,
            222222, 446446, 38593859, 565656, 1188511885, 824824824, 2121212121,
        ] {
            assert!(is_invalid_p2(n), "{n} should be invalid (part 2)");
        }
    }

    #[test]
    fn p2_valid() {
        for n in [5u64, 12, 242, 101, 1000, 1001] {
            assert!(!is_invalid_p2(n), "{n} should be valid (part 2)");
        }
    }

    // ---- end-to-end: parse the example line, then sum ----

    #[test]
    fn example_part1() {
        let ranges = parse_ranges(PUZZLE_EXAMPLE);
        assert_eq!(sum_invalid(&ranges, is_invalid_p1), 1_227_775_554);
    }

    #[test]
    fn example_part2() {
        let ranges = parse_ranges(PUZZLE_EXAMPLE);
        assert_eq!(sum_invalid(&ranges, is_invalid_p2), 4_174_379_265);
    }
}
