use crate::common;

/// The six puzzle colors, each with a single-letter code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    /// Parse a color from its single-letter code.
    const fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            _ => None,
        }
    }
}

/// Parse a code like `"o??v???y"`: each letter is a `Color`, `?` is a
/// wildcard that matches any color.
fn parse_code(s: &str) -> Vec<Option<Color>> {
    s.chars()
        .map(|c| match c {
            '?' => None,
            _ => Some(
                Color::from_char(c).expect("invalid color letter"),
            ),
        })
        .collect()
}

/// Fold `code` with step `l`: character `i` is stacked onto cell
/// `i % l`, so cell `k` receives `code[k], code[k + l], code[k + 2l], ...`.
///
/// Returns the folded code, or `None` when two different concrete colors
/// land in the same cell (wildcards are transparent).
fn fold(code: &[Option<Color>], l: usize) -> Option<Vec<Option<Color>>> {
    let mut folded: Vec<Option<Color>> = vec![None; l];
    for (i, c) in code.iter().enumerate() {
        if let Some(c) = c {
            match folded[i % l] {
                None => folded[i % l] = Some(*c),
                Some(f) if f != *c => return None,
                Some(_) => {}
            }
        }
    }
    Some(folded)
}

/// The minimal fold of `code`: the fold with the smallest step that
/// superimposes without conflict, wildcards left in place.
///
/// Returns `None` for an empty code; always succeeds otherwise, since
/// `l = code.len()` is trivially consistent.
fn minimal_fold(code: &[Option<Color>]) -> Option<Vec<Option<Color>>> {
    if code.is_empty() {
        return None;
    }
    for l in 1..=code.len() {
        if let Some(folded) = fold(code, l) {
            return Some(folded);
        }
    }
    unreachable!("l = code.len() is always consistent")
}

/// Part 1: sum of the minimal fold sizes of the codes, one per line.
fn part1(data: &str) -> i64 {
    common::non_empty_lines(data)
        .iter()
        .map(|line| minimal_fold(&parse_code(line)).unwrap().len() as i64)
        .sum()
}

/// Part 2: minimal fold size of all the codes concatenated into one line.
fn part2(data: &str) -> i64 {
    let line: String = common::non_empty_lines(data).join("");
    minimal_fold(&parse_code(&line)).unwrap().len() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(s: &str) -> Vec<Option<Color>> {
        parse_code(s)
    }

    #[test]
    fn folding() {
        // Step 5 folds "o??v???y" onto 5 cells without conflict; the
        // cells the code never touches stay wildcards.
        assert_eq!(
            fold(&code("o??v???y"), 5),
            Some(vec![
                Some(Color::Orange),
                None,
                Some(Color::Yellow),
                Some(Color::Violet),
                None,
            ])
        );
        // Step 2 lands `v` (pos 3) and `y` (pos 7) in the same cell.
        assert!(fold(&code("o??v???y"), 2).is_none());
        // All wildcards fold anywhere, leaving every cell free.
        assert!(fold(&code("???"), 1).unwrap().iter().all(|c| c.is_none()));
    }

    #[test]
    fn part1_examples() {
        // "rgbrgbrgbr" → "rgb" (3), "?rv" → step 2 (2), "???" → 1.
        assert_eq!(part1("rgbrgbrgbr\n?rv\n???"), 6);
    }

    #[test]
    fn part2_examples() {
        // Concatenating "ov" and "ov" gives "ovov", which folds at step 2
        // (whereas part 1 would sum 2 + 2 = 4).
        assert_eq!(part2("ov\nov"), 2);
        // "rg" + "??b" gives "rg??b": no shorter fold than the whole line.
        assert_eq!(part2("rg\n??b"), 5);
    }

    #[test]
    fn minimal_fold_examples() {
        // "o??v???y" folds minimally at step 5, wildcards left in place.
        assert_eq!(
            minimal_fold(&code("o??v???y")),
            Some(vec![
                Some(Color::Orange),
                None,
                Some(Color::Yellow),
                Some(Color::Violet),
                None,
            ])
        );
        // All wildcards: one free cell is enough.
        assert_eq!(minimal_fold(&code("???")), Some(vec![None]));
        // No shorter step works for "ov".
        assert_eq!(
            minimal_fold(&code("ov")),
            Some(vec![Some(Color::Orange), Some(Color::Violet)])
        );
        // Step 2 works for "ovov".
        assert_eq!(
            minimal_fold(&code("ovov")),
            Some(vec![Some(Color::Orange), Some(Color::Violet)])
        );
        // Empty code: no fold.
        assert!(minimal_fold(&code("")).is_none());
    }
}

pub fn run() {
    let data = common::read_input(2026, 4);

    let answer = part1(&data);
    common::report(4, 1, "sum of minimal fold sizes", answer);

    let answer = part2(&data);
    common::report(4, 2, "minimal fold size of the concatenated code", answer);
}
