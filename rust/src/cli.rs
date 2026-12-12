use clap::Parser;
use std::str::FromStr;

/// A day number (1-25), or every day.
#[derive(Clone, Debug)]
pub enum Day {
    All,
    One(u8),
}

// clap uses FromStr to turn the command-line text into a `Day`.
// An Err(String) is shown to the user as the error message.
impl FromStr for Day {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.eq_ignore_ascii_case("all") {
            return Ok(Day::All);
        }
        let day: u8 = s
            .parse()
            .map_err(|_| format!("`{s}` is not a day number or `all`"))?;
        if !(1..=25).contains(&day) {
            return Err(format!("day must be between 1 and 25, got {day}"));
        }
        Ok(Day::One(day))
    }
}

/// Run Advent of Code days
#[derive(Parser)]
pub struct Cli {
    /// Puzzle year, e.g. 2026
    pub year: u16,

    /// Day number (1-25), or `all`
    pub day: Day,

    /// Run the dayNN.test.N.txt examples
    #[arg(long)]
    pub test: bool,

    /// Runs per part; the median is reported
    #[arg(long, default_value_t = 3)]
    pub bench: u32,
}
