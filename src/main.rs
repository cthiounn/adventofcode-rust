mod common;
mod y2025;
mod y2026;

/// Dispatch macro: one line per implemented day.
///
/// Add a new day by adding one entry — the `::run()` call is generated:
/// ```ignore
/// dispatch_days!(year, day;
///     (2025, 1) => y2025::day01::run,
///     (2025, 2) => y2025::day02::run,
///     (2026, 3) => y2026::day03::run,  // ← new day, just add this line
/// );
/// ```
macro_rules! dispatch_days {
    ($year:expr, $day:expr; $( ($y:expr, $d:expr) => $run:path ),* $(,)?) => {
        match ($year, $day) {
            $( ($y, $d) => $run(), )*
            _ => println!("Day {}-{} isn't implemented yet.", $year, $day),
        }
    };
}

fn main() {
    // `args[0]` is the program name; the following are the arguments we pass
    // after `--`, e.g. `cargo run -- 2026 1`.
    let args: Vec<String> = std::env::args().collect();

    // `.get()` returns an Option (None if out of bounds), so missing args
    // fall back to a default instead of panicking on indexing.
    let year: u32 = args
        .get(1)
        .map(|s| {
            s.parse()
                .expect("pass a valid year, e.g. `cargo run -- 2026 1`")
        })
        .unwrap_or(2026);

    let day: u32 = args
        .get(2)
        .map(|s| {
            s.parse()
                .expect("pass a valid day, e.g. `cargo run -- 2026 1`")
        })
        .unwrap_or(1);

    dispatch_days!(year, day;
        (2025, 1) => y2025::day01::run,
        (2025, 2) => y2025::day02::run,
        (2026, 1) => y2026::day01::run,
        (2026, 2) => y2026::day02::run,
        (2026, 3) => y2026::day03::run,
        (2026, 4) => y2026::day04::run,
        (2026, 5) => y2026::day05::run,
        (2026, 6) => y2026::day06::run,
        (2026, 7) => y2026::day07::run,
        (2026, 8) => y2026::day08::run,
        (2026, 9) => y2026::day09::run,
        (2026, 10) => y2026::day10::run,
        (2026, 11) => y2026::day11::run,
        (2026, 12) => y2026::day12::run,
    );
}
