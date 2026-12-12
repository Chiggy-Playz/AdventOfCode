//! Runs registered days: one day, its `--test` examples, or every day in a table.
//!
//! Mirrors python/aoc.py. Examples are `dayNN.test.N.txt` with an optional
//! `.out` file next to each (line 1 = part 1, line 2 = part 2, `-` = n/a).
//! A `dayNN.out` next to the real input is checked too, if it exists.

use crate::cli::{Cli, Day};
use crate::days::{self, Part};
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// A part slower than this is not repeated for `--bench`.
const SLOW_NS: u128 = 1_000_000_000;

/// Runs what the command line asked for and returns the process exit code.
pub fn run(cli: &Cli) -> i32 {
    let runs = cli.bench.max(1) as usize;
    match cli.day {
        Day::All => cmd_all(cli.year, runs, cli.test),
        Day::One(d) if cli.test => cmd_test(cli.year, d),
        Day::One(d) => cmd_day(cli.year, d, runs),
    }
}

// ---------- running a part ----------

struct Outcome {
    answer: String,
    ns: u128,
    error: bool,
}

/// Runs a part `runs` times and returns the first answer and the median time.
/// A panic inside the part becomes an error outcome instead of killing the run.
fn run_part(part: Part, lines: &[&str], runs: usize) -> Outcome {
    // The panic is reported as an ERROR row; don't also print the default message.
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));

    let result = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut times = Vec::with_capacity(runs);
        let mut answer = String::new();
        for i in 0..runs {
            let start = Instant::now();
            let result = part(lines);
            let elapsed = start.elapsed().as_nanos();
            times.push(elapsed);
            if i == 0 {
                answer = result;
            }
            if elapsed > SLOW_NS {
                break;
            }
        }
        (answer, median(&mut times))
    }));

    panic::set_hook(default_hook);

    match result {
        Ok((answer, ns)) => Outcome { answer, ns, error: false },
        Err(payload) => {
            let msg = payload
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "panic".to_string());
            Outcome { answer: format!("ERROR {msg}"), ns: 0, error: true }
        }
    }
}

fn median(times: &mut [u128]) -> u128 {
    times.sort_unstable();
    let mid = times.len() / 2;
    if times.len() % 2 == 1 {
        times[mid]
    } else {
        (times[mid - 1] + times[mid]) / 2
    }
}

// ---------- expected answers ----------

#[derive(Clone, Copy, PartialEq)]
enum Check {
    /// Nothing to compare against.
    None,
    Ok,
    Wrong,
}

impl Check {
    fn of(answer: &str, expected: Option<&str>) -> Check {
        match expected {
            None => Check::None,
            Some(want) if want == answer => Check::Ok,
            Some(_) => Check::Wrong,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Check::None => "",
            Check::Ok => "ok",
            Check::Wrong => "WRONG",
        }
    }
}

/// `[part1, part2]` expected answers from a `.out` file, or None if there is no file.
fn read_expected(path: &Path) -> Option<[Option<String>; 2]> {
    let text = fs::read_to_string(path).ok()?;
    let mut lines = text.lines().map(|l| {
        let l = l.trim();
        if l.is_empty() || l == "-" { None } else { Some(l.to_string()) }
    });
    Some([lines.next().flatten(), lines.next().flatten()])
}

// ---------- paths and input ----------

fn inputs_dir(year: u16) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../inputs").join(year.to_string())
}

fn read_input(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("can't read {}: {e}", path.display()))
}

/// The `dayNN.test.N.txt` files for a day, ordered by N.
fn test_files(year: u16, day: u8) -> Vec<(u32, PathBuf)> {
    let prefix = format!("day{day:02}.test.");
    let mut files: Vec<(u32, PathBuf)> = fs::read_dir(inputs_dir(year))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let n = name.strip_prefix(&prefix)?.strip_suffix(".txt")?.parse().ok()?;
            Some((n, entry.path()))
        })
        .collect();
    files.sort();
    files
}

// ---------- formatting ----------

fn fmt_time(ns: u128) -> String {
    let t = ns as f64 / 1e9; // seconds
    if t < 1e-6 {
        format!("{:.2} ns", t * 1e9)
    } else if t < 1e-3 {
        format!("{:.2} µs", t * 1e6)
    } else if t < 1.0 {
        format!("{:.2} ms", t * 1e3)
    } else if t < 60.0 {
        format!("{t:.2} s")
    } else if t < 3600.0 {
        format!("{} min {:.2} s", (t / 60.0) as u32, t % 60.0)
    } else {
        format!("{} hr {} min {:.2} s", (t / 3600.0) as u32, ((t % 3600.0) / 60.0) as u32, t % 60.0)
    }
}

// ---------- one day on the real input ----------

struct Row {
    outcome: Outcome,
    check: Check,
    want: Option<String>,
}

fn real_rows(year: u16, day: u8, runs: usize) -> Result<[Row; 2], String> {
    let (part1, part2) = days::lookup(year, day).ok_or("no solution registered in days.rs")?;
    let path = inputs_dir(year).join(format!("day{day:02}.txt"));
    let text = read_input(&path)?;
    let lines: Vec<&str> = text.lines().collect();
    let expected = read_expected(&path.with_extension("out"));

    let row = |part: Part, i: usize| {
        let outcome = run_part(part, &lines, runs);
        let want = expected.as_ref().and_then(|e| e[i].clone());
        let check = Check::of(&outcome.answer, want.as_deref());
        Row { outcome, check, want }
    };
    Ok([row(part1, 0), row(part2, 1)])
}

fn cmd_day(year: u16, day: u8, runs: usize) -> i32 {
    let rows = match real_rows(year, day, runs) {
        Ok(rows) => rows,
        Err(e) => {
            println!("{year} day {day:02}: {e}");
            return 1;
        }
    };
    println!("{year} day {day:02}");
    for (i, row) in rows.iter().enumerate() {
        let extra = match (row.check, &row.want) {
            (Check::Wrong, Some(want)) => format!(" (expected {want})"),
            _ => String::new(),
        };
        println!(
            "  part{}  {:<24} {:>10}  {}{extra}",
            i + 1,
            row.outcome.answer,
            fmt_time(row.outcome.ns),
            row.check.label(),
        );
    }
    let bad = rows.iter().any(|r| r.outcome.error || r.check == Check::Wrong);
    bad as i32
}

// ---------- examples ----------

fn cmd_test(year: u16, day: u8) -> i32 {
    let Some((part1, part2)) = days::lookup(year, day) else {
        println!("{year} day {day:02}: no solution registered in days.rs");
        return 1;
    };
    let files = test_files(year, day);
    if files.is_empty() {
        println!("{year} day {day:02}: no test files");
        return 1;
    }

    println!("{year} day {day:02} tests");
    let mut failed = false;
    for (n, path) in files {
        let text = match read_input(&path) {
            Ok(t) => t,
            Err(e) => {
                println!("  test {n}  {e}");
                failed = true;
                continue;
            }
        };
        let lines: Vec<&str> = text.lines().collect();
        let expected = read_expected(&path.with_extension("out"));

        let note = if expected.is_none() { "  (no .out file, nothing to compare)" } else { "" };
        println!("  test {n}{note}");

        for (i, part) in [part1, part2].into_iter().enumerate() {
            let outcome = run_part(part, &lines, 1);
            let name = i + 1;
            let cell = match expected.as_ref().map(|e| &e[i]) {
                None => format!("part{name} {}", outcome.answer),
                Some(None) => format!("part{name} n/a"),
                Some(Some(want)) if *want == outcome.answer => format!("part{name} PASS ({})", outcome.answer),
                Some(Some(want)) => {
                    failed = true;
                    format!("part{name} FAIL (got {}, expected {want})", outcome.answer)
                }
            };
            println!("    {cell}");
        }
    }
    failed as i32
}

// ---------- every day ----------

fn cmd_all(year: u16, runs: usize, test: bool) -> i32 {
    let days: Vec<u8> = (1..=25).filter(|&d| days::lookup(year, d).is_some()).collect();
    if days.is_empty() {
        println!("{year}: no days registered in days.rs");
        return 1;
    }
    if test {
        return days.iter().map(|&d| cmd_test(year, d)).max().unwrap_or(0);
    }

    println!("{:<5}{:>12}{:>12}{:>15}   check", "day", "part1", "part2", "total");
    let mut total_ns = 0;
    let mut bad = false;
    for day in days {
        let rows = match real_rows(year, day, runs) {
            Ok(rows) => rows,
            Err(e) => {
                println!("{day:02}   {e}");
                bad = true;
                continue;
            }
        };
        let [r1, r2] = &rows;
        let day_ns = r1.outcome.ns + r2.outcome.ns;
        total_ns += day_ns;

        let status = if rows.iter().any(|r| r.outcome.error) {
            "ERROR"
        } else if rows.iter().any(|r| r.check == Check::Wrong) {
            "WRONG"
        } else if rows.iter().all(|r| r.check == Check::Ok) {
            "ok"
        } else {
            "-"
        };
        bad |= status == "ERROR" || status == "WRONG";

        println!(
            "{day:02}   {:>12}{:>12}{:>15}   {status}",
            fmt_time(r1.outcome.ns),
            fmt_time(r2.outcome.ns),
            fmt_time(day_ns),
        );
    }

    println!("{}", "-".repeat(50));
    println!("{year} total{:>17}{:>15}", "", fmt_time(total_ns));
    bad as i32
}
