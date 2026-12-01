use std::fs;
use itertools::Itertools;

// Relative to where you run cargo from (the `aoc/` folder).
const INPUT: &str = "input/2026/day01.txt";

fn count(list_numbers: &[&str],ascending:bool) -> i64 {
    let mut numbers=  list_numbers.iter().map(|s| s.parse::<i64>().unwrap()).collect::<Vec<_>>();
    numbers.sort();
    let mut counts: Vec<(i64,usize)> = numbers.iter().copied().chunk_by(|x| *x).into_iter().map(|(k,g)| (k,g.count())).collect();
    if ascending{
        counts.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
    }else{
        counts.sort_by_key(|(_, c)| *c);
    }
    let top3 = counts.into_iter().take(3).collect::<Vec<_>>();
    top3.iter().map(|(k,_)| *k).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[&str] = &[
        "57", "57", "55", "57", "76", "78", "57", "45", "43", "78",
        "43", "76", "43", "78", "57", "45", "57", "76", "43", "43", "76",
    ];

    #[test]
    fn part1_top3_most_common() {
        // 57 (x6), 43 (x5), 76 (x4) -> 57 * 43 * 76
        assert_eq!(count(SAMPLE, true), 186276);
    }

    #[test]
    fn part2_top3_least_common() {
        // 55 (x1), 45 (x2), 78 (x3) -> 55 * 45 * 78
        assert_eq!(count(SAMPLE, false), 193050);
    }
}

pub fn run() {
    // Read the whole input file into a String.
    let data = fs::read_to_string(INPUT).expect("could not read input file");

    // Collect the non-blank lines into a Vec<&str>.
    let counts: Vec<&str> = data
        .lines()
        .filter(|l| !l.trim().is_empty())
        .collect();

    let answer = count(&counts,true);
    println!("Day 1 part 1: password = {answer}");
    
    let answer = count(&counts,false);
    println!("Day 1 part 2: password = {answer}");
}
