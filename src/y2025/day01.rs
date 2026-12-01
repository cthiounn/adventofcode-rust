use std::fs;

// Relative to where you run cargo from (the `aoc/` folder).
const INPUT: &str = "input/2025/day01.txt";

/// Floor division: quotient rounded down (toward -infinity).
///
/// Rust's `/` truncates toward zero, so `(-30) / 100 == 0`, but we want
/// `-0.3` rounded down to `-1`. The fix: when there is a remainder and the
/// two numbers have different signs, the truncated quotient is one too high.
fn floor_div(a: i64, b: i64) -> i64 {
    let q = a / b;
    let r = a % b;
    if r != 0 && (a < 0) != (b < 0) {
        q - 1
    } else {
        q
    }
}

/// Ceil division: quotient rounded up (toward +infinity).
///
/// Same sign issue as `floor_div`, but mirrored: the truncated quotient is
/// one too low when there is a remainder and the two numbers have the *same*
/// sign (e.g. `50 / 100 == 0`, but the ceiling of `0.5` is `1`).
fn ceil_div(a: i64, b: i64) -> i64 {
    let q = a / b;
    let r = a % b;
    if r != 0 && (a < 0) == (b < 0) {
        q + 1
    } else {
        q
    }
}

/// Core puzzle logic, shared by both parts. Separated from file I/O so we
/// can unit-test it without touching the filesystem.
///
/// `count_crossings` picks the counting rule:
/// - `false` (part 1): only *landings* count — the rotation ends exactly on 0.
/// - `true`  (part 2): *every* visit counts — passing through 0 mid-rotation
///   counts too (a large rotation like L540 can visit 0 several times).
///
/// Trick: track the position as an *unbounded* signed integer instead of
/// reducing it modulo 100. Every multiple of 100 on that number line is a
/// "0" on the dial, so one rotation from `pos` to `next` visits 0 as many
/// times as there are multiples of 100 in the interval it covers:
///
/// - rotating right (`next > pos`): the multiples in `(pos, next]`
/// - rotating left  (`next < pos`): the multiples in `[next, pos)`
///
/// The starting position is excluded (it was already "visited" before this
/// step); the ending position is included (landing on 0 counts).
/// Counting the multiples of 100 in such an interval is just a division by
/// 100 — floor for the right case, ceil for the left one. (The landing-only
/// rule is simpler: the step counts iff `next` is a multiple of 100.)
///
/// `rotations` is a slice of `&str`, e.g. `&["L68", "L232", ...]`.
/// Distances may be larger than 100 (a rotation of L540 spans five full
/// turns), so we do *not* reduce them modulo 100.
fn count_zero_visits(rotations: &[&str], count_crossings: bool) -> u32 {
    // `mut` = mutable (reassignable). Without it, `let pos = 50;` would be
    // immutable and reassigning would be a compile error.
    let mut pos: i64 = 50;  // dial starts at 50; unbounded, can go past 99 or below 0
    let mut count: u32 = 0; // how many times we visit 0

    for line in rotations {
        // First character is the direction: 'L' or 'R'.
        // `.chars().next()` returns an Option<char>; `.unwrap()` takes the
        // value (the input guarantees a first char exists).
        let dir = line.chars().next().unwrap();

        // The rest of the line is the distance. `line[1..]` slices off the
        // first character (works because the input is ASCII). `.parse()`
        // turns the text into a number — the turbofish `::<i64>` says which
        // type to parse INTO. No `% 100` this time: a distance can span
        // several full turns and that matters.
        let dist: i64 = line[1..].parse::<i64>().unwrap();

        // Where the dial ends up on the unbounded number line. `match` is
        // like a switch, and the compiler checks that every case is handled.
        let next = match dir {
            'R' => pos + dist,
            'L' => pos - dist,
            _ => panic!("unexpected direction in {line:?}"),
        };

        // How many times did we visit 0 during this rotation?
        count += if count_crossings {
            // Part 2: every multiple of 100 we pass on the way.
            if next > pos {
                floor_div(next, 100) - floor_div(pos, 100)
            } else if next < pos {
                ceil_div(pos, 100) - ceil_div(next, 100)
            } else {
                0 // dist == 0: no movement, no visit
            }
        } else if next % 100 == 0 {
            // Part 1: only the landing at the end of the step counts.
            // (`x % 100 == 0` still works for negative x: -200 % 100 == 0.)
            1
        } else {
            0
        } as u32;

        pos = next;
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

    let part1 = count_zero_visits(&rotations, false);
    let part2 = count_zero_visits(&rotations, true);
    println!("Day 1 part 1: password = {part1}");
    println!("Day 1 part 2: password = {part2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example from the puzzle statement, shared by the part 1 and
    /// part 2 tests. Lives in `mod tests` (cfg(test)) so it is not
    /// compiled into the normal binary.
    const PUZZLE_EXAMPLE: &[&str] = &[
        "L68", "L30", "R48", "L5", "R60",
        "L55", "L1", "L99", "R14", "L82",
    ];

    #[test]
    fn matches_the_puzzle_example() {
        // The puzzle states the answer for this input is 3.
        assert_eq!(count_zero_visits(PUZZLE_EXAMPLE, false), 3);
    }

    #[test]
    fn part2_no_crossing() {
        // 50 +R38-> 88 and 50 -L38-> 12: 0 is never visited.
        assert_eq!(count_zero_visits(&["R38"], true), 0);
        assert_eq!(count_zero_visits(&["L38"], true), 0);
    }

    #[test]
    fn part2_landing_on_zero_counts() {
        // 50 -L50-> 0 and 50 +R50-> 100 (which is 0 on the dial):
        // one crossing each, even though part 1 also sees these.
        assert_eq!(count_zero_visits(&["L50"], true), 1);
        assert_eq!(count_zero_visits(&["R50"], true), 1);
    }

    #[test]
    fn part2_large_rotation() {
        // 50 -L540-> -490: the dial passes through 0, -100, -200, -300,
        // -400 => 5 crossings. (From a different starting position the same
        // L540 would cross 6 times — the count depends on where we start.)
        assert_eq!(count_zero_visits(&["L540"], true), 5);
    }

    #[test]
    fn part2_crossing_then_continuing() {
        // 50 -L38-> 12 (no 0 in between), then -L232-> -220, which passes
        // through 0 (after 12 notches), -100 (after 112) and -200 (after
        // 212) => 3 crossings in total, not 2: the offset from the starting
        // position adds one extra pass before the "full turns" begin.
        assert_eq!(count_zero_visits(&["L38", "L232"], true), 3);
    }

    #[test]
    fn part2_starting_at_zero_is_not_recrossed() {
        // 50 -L50-> 0 (lands on 0: 1 crossing), then +R50-> 50: we start
        // this step *at* 0 but don't revisit it => still 1 in total.
        assert_eq!(count_zero_visits(&["L50", "R50"], true), 1);
    }

    #[test]
    fn part2_puzzle_example() {
        // Same 10 rotations as part 1, but counting passes through 0,
        // not just landings: the answer grows from 3 to 6.
        assert_eq!(count_zero_visits(PUZZLE_EXAMPLE, true), 6);
    }
}
