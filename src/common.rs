/// Read the puzzle input file for a given year/day.
/// Panics with a clear message if the file is missing.
pub fn read_input(year: u32, day: u32) -> String {
    let path = format!("input/{year}/day{day:02}.txt");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read input file `{path}`: {e}"))
}

/// Collect the non-blank lines of a string into a `Vec`.
pub fn non_empty_lines(data: &str) -> Vec<&str> {
    data.lines().filter(|l| !l.trim().is_empty()).collect()
}
