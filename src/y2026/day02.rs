use std::fs;
use itertools::Itertools;

// Relative to where you run cargo from (the `aoc/` folder).
const INPUT: &str = "input/2026/day02.txt";

// The waypoints repeat in this fixed 6-color order; the robot starts on a red one.
const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

/// Distance from a waypoint of color `a` to the very next waypoint of color
/// `b` ahead of it. The robot never stays put, so `a == b` means a full
/// cycle of 6 steps.
fn distance(a: char, b: char) -> usize {
    let from = COLORS.iter().position(|&c| c == a).expect("unknown waypoint color");
    let to = COLORS.iter().position(|&c| c == b).expect("unknown waypoint color");
    // Steps forward until the color matches; a full cycle (6) when the
    // current waypoint already has that color.
    let d = (to + 6 - from) % 6;
    if d == 0 { 6 } else { d }
}

// Total distance the robot travels following the given program.
//
// The robot sits on the infinite repeating sequence `roygbvroygbv...`,
// starting on a red waypoint. An instruction tells it the color of the
// waypoint it must reach: the *very next* one strictly ahead of it.
fn total_distance(program: &str) -> i64 {
    let mut color = 'r'; // the robot starts at a red waypoint
    program
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| {
            let d = distance(color, c);
            color = c; // the robot lands on a `c` waypoint
            d as i64
        })
        .sum()
}

/// The program's characters sorted in the fixed order r, v, b, g, y, o.
/// (Stable sort; whitespace is ignored.)
fn sort_program(program: &str) -> String {
    let mut chars: Vec<char> = program.chars().filter(|c| !c.is_whitespace()).collect();
    chars.sort_by_key(|c| "rvbgyo".find(*c).unwrap_or(usize::MAX));
    chars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Per-step distances, mirroring the puzzle's `obbvb` diagram:
    // r->o=1, o->b=3, b->b=6, b->v=1, v->b=5.
    #[test]
    fn distance_single_steps() {
        assert_eq!(distance('r', 'o'), 1);
        assert_eq!(distance('o', 'b'), 3);
        assert_eq!(distance('b', 'b'), 6);
        assert_eq!(distance('b', 'v'), 1);
        assert_eq!(distance('v', 'b'), 5);
    }

    // Same color means the *next* waypoint, one full cycle ahead.
    #[test]
    fn distance_same_color_is_full_cycle() {
        for c in COLORS {
            assert_eq!(distance(c, c), 6);
        }
    }

    // Examples from the puzzle statement.
    #[test]
    fn obbvb_travels_16() {
        assert_eq!(total_distance("obbvb"), 16);
    }

    #[test]
    fn roygbv_travels_11() {
        assert_eq!(total_distance("roygbv"), 11);
    }

    #[test]
    fn vbgyor_travels_30() {
        assert_eq!(total_distance("vbgyor"), 30);
    }

    #[test]
    fn vvvvvv_travels_35() {
        assert_eq!(total_distance("vvvvvv"), 35);
    }

    #[test]
    fn sort_program_order_rvbgyo() {
        // o(5), b(2), b(2), y(4), b(2) -> b b b y o
        assert_eq!(sort_program("obbyb"), "bbbyo");
        assert_eq!(sort_program("roygbv"), "rvbgyo");
        assert_eq!(sort_program("vvvvvv"), "vvvvvv");
    }

    #[test]
    fn char_counts_histogram() {
        // obbvb = o, b, b, v, b -> { o: 1, b: 3, v: 1 }
        let counts = char_counts("obbvb");
        assert_eq!(counts[&'o'], 1);
        assert_eq!(counts[&'b'], 3);
        assert_eq!(counts[&'v'], 1);
        assert_eq!(counts.len(), 3);
    }
}

pub fn run() {
    // Read the whole input file into a String.
    let data = fs::read_to_string(INPUT).expect("could not read input file");

    let answer = total_distance(&data);
    println!("Day 2 part 1: distance = {answer}");

    let answer = total_distance(&sort_program(&data));
    println!("Day 2 part 2: distance = {answer}");

}
