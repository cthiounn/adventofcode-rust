use crate::common;

/// Part 1 test: are the four corners of the axis-aligned square with
/// top-left corner `(i, j)` and side `l` all `#`?
fn square_test(grid: &[Vec<char>], i: usize, j: usize, l: usize) -> bool {
    grid[i][j] == '#'
        && grid[i + l][j] == '#'
        && grid[i + l][j + l] == '#'
        && grid[i][j + l] == '#'
}

fn part1(grid: &[Vec<char>]) -> i64 {
    let n = grid.len();
    let m = grid[0].len();

    (0..n)
        .flat_map(|i| (0..m).map(move |j| (i, j)))
        .flat_map(|(i, j)| (1..(n - i).min(m - j)).map(move |l| (i, j, l)))
        .filter(|&(i, j, l)| square_test(grid, i, j, l))
        .count() as i64
}

/// A square in any orientation, seen from its canonical corner
/// P = (i, j) (topmost, leftmost on ties) and the shape of its two edges
/// `u = (a, b)` with `a >= 0`, `b >= 1`, where `v = (b, -a)` is the 90°
/// rotation (integer arithmetic, no trigonometry):
///
///     P,  P + (a, b),  P + (b, -a),  P + (a + b, b - a)
///
/// `a = 0` gives back the axis-aligned squares of part 1; `a > 0` the
/// rotated ones. The canonical corner being unique per square, each square
/// is counted exactly once.
fn rotated_square_test(grid: &[Vec<char>], i: usize, j: usize, a: usize, b: usize) -> bool {
    grid[i][j] == '#'
        && grid[i + a][j + b] == '#'
        && grid[i + b][j - a] == '#'
        && grid[i + a + b][j + b - a] == '#'
}

/// Part 2 solution: all squares, whatever their orientation.
fn part2(grid: &[Vec<char>]) -> i64 {
    let n = grid.len();
    let m = grid[0].len();

    let mut count = 0i64;
    for a in 0..n.min(m) {
        for b in 1..(n - a).min(m - a) {
            // Contraintes : i + a + b < n  et  a <= j  et  j + b < m.
            for i in 0..n - a - b {
                for j in a..m - b {
                    if rotated_square_test(grid, i, j, a, b) {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    // Examples from the puzzle statement, part 1.
    #[test]
    fn part1_examples() {
        assert_eq!(
            part1(&grid(&["#...#", ".....", ".....", ".....", "#...#"])),
            1
        );
        assert_eq!(part1(&grid(&[".##..", ".##..", ".....", ".....", "....."])), 1);
        assert_eq!(
            part1(&grid(&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"])),
            5
        );
        // Full 5x5 block: 16 + 9 + 4 + 1
        assert_eq!(part1(&grid(&["#####"; 5])), 30);
    }

    // Examples from the puzzle statement, part 2.
    #[test]
    fn part2_examples() {
        // The diamond of 4 trees is only a square in part 2.
        assert_eq!(part1(&grid(&[".#.", "###", ".#."])), 0);
        assert_eq!(part2(&grid(&[".#.", "###", ".#."])), 1);
        // Full 7x7 block: 91 aligned + 105 rotated.
        assert_eq!(part1(&grid(&["#######"; 7])), 91);
        assert_eq!(part2(&grid(&["#######"; 7])), 196);
    }
}

pub fn run() {
    let data = common::read_input(2026, 3);

    let grid = common::parse_grid(&data);

    let answer = part1(&grid);
    common::report(3, 1, "aligned squares", answer);

    let answer = part2(&grid);
    common::report(3, 2, "all squares", answer);
}
