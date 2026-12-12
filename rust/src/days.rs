//! Registry of solved days. To add a day:
//!   1. create src/yYYYY/dayNN.rs with `part1` and `part2`
//!   2. add `pub mod dayNN;` to src/yYYYY/mod.rs
//!   3. add one line to `lookup` below

use crate::y2026;

/// A part takes the input as lines and returns the answer.
pub type Part = fn(&[&str]) -> String;

/// The (part1, part2) functions for a day, or None if it isn't registered.
pub fn lookup(year: u16, day: u8) -> Option<(Part, Part)> {
    Some(match (year, day) {
        (2026, 1) => (y2026::day01::part1, y2026::day01::part2),
        _ => return None,
    })
}
