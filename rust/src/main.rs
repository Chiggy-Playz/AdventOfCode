mod cli;

use clap::Parser;
use cli::{Cli, Day};

fn main() {
    let cli = Cli::parse();

    println!(
        "Year {}, day {}",
        cli.year,
        match cli.day {
            Day::All => "all".to_string(),
            Day::One(d) => d.to_string(),
        }
    );
}
