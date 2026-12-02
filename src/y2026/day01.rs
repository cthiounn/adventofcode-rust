use crate::common;
use itertools::Itertools;

/// L'ordre dans lequel on extrait le top 3.
#[derive(Debug, Clone, Copy)]
enum Order {
    /// Les nombres les plus fréquents d'abord (part 1).
    MostCommon,
    /// Les nombres les moins fréquents d'abord (part 2).
    LeastCommon,
}

/// Product of the top-3 numbers by frequency, in the given order.
fn top3_product(numbers: &[&str], order: Order) -> i64 {
    let mut nums: Vec<i64> = numbers.iter().map(|s| s.parse().unwrap()).collect();
    nums.sort();

    let mut counts: Vec<(i64, usize)> = nums
        .iter()
        .copied()
        .chunk_by(|x| *x)
        .into_iter()
        .map(|(k, g)| (k, g.count()))
        .collect();

    match order {
        Order::MostCommon => counts.sort_by_key(|(_, c)| std::cmp::Reverse(*c)),
        Order::LeastCommon => counts.sort_by_key(|(_, c)| *c),
    }

    counts.into_iter().take(3).map(|(k, _)| k).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[&str] = &[
        "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78", "57",
        "45", "57", "76", "43", "43", "76",
    ];

    #[test]
    fn part1_top3_most_common() {
        // 57 (x6), 43 (x5), 76 (x4) -> 57 * 43 * 76
        assert_eq!(top3_product(SAMPLE, Order::MostCommon), 186276);
    }

    #[test]
    fn part2_top3_least_common() {
        // 55 (x1), 45 (x2), 78 (x3) -> 55 * 45 * 78
        assert_eq!(top3_product(SAMPLE, Order::LeastCommon), 193050);
    }
}

pub fn run() {
    let data = common::read_input(2026, 1);
    let counts = common::non_empty_lines(&data);

    let answer = top3_product(&counts, Order::MostCommon);
    println!("Day 1 part 1: password = {answer}");

    let answer = top3_product(&counts, Order::LeastCommon);
    println!("Day 1 part 2: password = {answer}");
}
