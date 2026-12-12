mod cli;
mod days;
mod runner;
mod y2026;

use clap::Parser;

fn main() {
    let cli = cli::Cli::parse();
    std::process::exit(runner::run(&cli));
}
