"""Run Advent of Code days.

    aoc.py YEAR DAY            run one day on the real input
    aoc.py YEAR DAY --test     run every example (dayNN.test.N.txt) and check it
    aoc.py YEAR all            run every day, print a table and the year total

A day defines part1(lines) and part2(lines) and returns the answer.
Examples are dayNN.test.1.txt, dayNN.test.2.txt, ... each with an optional
matching .out file: line 1 = part 1 answer, line 2 = part 2, "-" = not applicable.
A dayNN.out next to the real input is checked too, if you add one.
"""

import argparse
import importlib
import inspect
import statistics
import sys
from time import perf_counter_ns

from utils.paths import inputs_path, root_path
from utils.timing import format_time

GOAL_S = 10  # year total goal, in seconds
SLOW_NS = 1_000_000_000  # a part slower than this is not repeated


def read_lines(path):
    lines = path.read_text().split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    return lines


def read_expected(path):
    """[part1, part2] expected answers, or None if there is no file. '-' -> None."""
    if not path.exists():
        return None
    out = read_lines(path) + ["-", "-"]
    return [None if x.strip() in ("", "-") else x.strip() for x in out[:2]]


def get_parts(year, day):
    """(part1, part2) functions, or None if the day can't be run by this runner."""
    if not (root_path / "python" / str(year) / f"day{day:02}.py").exists():
        return None
    mod = importlib.import_module(f"{year}.day{day:02}")
    fns = []
    for name in ("part1", "part2"):
        fn = getattr(mod, name, None)
        required = (
            [p for p in inspect.signature(fn).parameters.values() if p.default is p.empty]
            if callable(fn)
            else []
        )
        fns.append(fn if len(required) == 1 else None)
    return fns if all(fns) else None


def run_part(fn, lines, runs):
    """(answer as str, median time in ns). Only part functions are timed."""
    try:
        times, answer = [], None
        for i in range(runs):
            arg = list(lines)
            start = perf_counter_ns()
            result = fn(arg)
            elapsed = perf_counter_ns() - start
            times.append(elapsed)
            if i == 0:
                answer = str(result)
            if elapsed > SLOW_NS:
                break
        return answer, int(statistics.median(times))
    except Exception as e:
        return f"ERROR {type(e).__name__}: {e}", 0


def check(answer, expected):
    """'ok' / 'WRONG' / '' (nothing to compare against)."""
    if expected is None:
        return ""
    return "ok" if answer == expected else "WRONG"


def real_input(year, day):
    return inputs_path / str(year) / f"day{day:02}.txt"


def run_real(year, day, runs):
    fns = get_parts(year, day)
    if fns is None:
        return None
    lines = read_lines(real_input(year, day))
    expected = read_expected(real_input(year, day).with_suffix(".out"))
    rows = []
    for i, fn in enumerate(fns):
        answer, ns = run_part(fn, lines, runs)
        want = expected[i] if expected else None
        rows.append((answer, ns, check(answer, want), want))
    return rows


def cmd_day(year, day, runs):
    rows = run_real(year, day, runs)
    if rows is None:
        print(f"{year} day {day:02}: no part1(lines)/part2(lines) to run")
        return 1
    print(f"{year} day {day:02}")
    for i, (answer, ns, status, want) in enumerate(rows, 1):
        extra = f" (expected {want})" if status == "WRONG" else ""
        print(f"  part{i}  {answer:<24} {format_time(ns, is_ns=True):>10}  {status}{extra}")
    return 1 if any(r[2] == "WRONG" for r in rows) else 0


def cmd_test(year, day):
    fns = get_parts(year, day)
    if fns is None:
        print(f"{year} day {day:02}: no part1(lines)/part2(lines) to run")
        return 1
    folder = inputs_path / str(year)
    files = sorted(folder.glob(f"day{day:02}.test.*.txt"), key=lambda p: int(p.stem.split(".")[-1]))
    if not files:
        print(f"{year} day {day:02}: no test files")
        return 1
    failed = 0
    print(f"{year} day {day:02} tests")
    for path in files:
        n = path.stem.split(".")[-1]
        lines = read_lines(path)
        expected = read_expected(path.with_suffix(".out"))
        cells = []
        for i, fn in enumerate(fns):
            answer, _ = run_part(fn, lines, 1)
            if expected is None:
                cells.append(f"part{i + 1} {answer}")
            elif expected[i] is None:
                cells.append(f"part{i + 1} n/a")
            elif answer == expected[i]:
                cells.append(f"part{i + 1} PASS")
            else:
                failed += 1
                cells.append(f"part{i + 1} FAIL (got {answer}, expected {expected[i]})")
        note = "" if expected else "  (no .out file, nothing to compare)"
        print(f"  test {n}  " + "   ".join(cells) + note)
    return 1 if failed else 0


def cmd_all(year, runs, test):
    folder = root_path / "python" / str(year)
    days = sorted(int(p.stem[3:]) for p in folder.glob("day*.py"))
    if test:
        return max([cmd_test(year, d) for d in days] or [0])
    print(f"{'day':<5}{'part1':>12}{'part2':>12}{'total':>12}   check")
    total_ns, bad = 0, 0
    for day in days:
        rows = run_real(year, day, runs)
        if rows is None:
            print(f"{day:02}   skipped (needs part1(lines) and part2(lines))")
            continue
        day_ns = rows[0][1] + rows[1][1]
        total_ns += day_ns
        statuses = {r[2] for r in rows}
        if any(r[0].startswith("ERROR") for r in rows):
            check_col = "ERROR"
        else:
            check_col = "WRONG" if "WRONG" in statuses else ("ok" if statuses == {"ok"} else "-")
        bad += check_col in ("WRONG", "ERROR")
        print(
            f"{day:02}   "
            f"{format_time(rows[0][1], is_ns=True):>12}"
            f"{format_time(rows[1][1], is_ns=True):>12}"
            f"{format_time(day_ns, is_ns=True):>12}   {check_col}"
        )
    verdict = "under" if total_ns / 1e9 < GOAL_S else "OVER"
    print("-" * 47)
    print(f"{year} total{'':>20}{format_time(total_ns, is_ns=True):>12}   {verdict} the {GOAL_S} s goal")
    return 1 if bad else 0


def main():
    ap = argparse.ArgumentParser(prog="aoc", description="Run Advent of Code days.")
    ap.add_argument("year", type=int)
    ap.add_argument("day", help="day number, or 'all'")
    ap.add_argument("--test", action="store_true", help="run the dayNN.test.N.txt examples")
    ap.add_argument("--bench", type=int, default=3, metavar="N", help="runs per part, median is reported (default 3)")
    args = ap.parse_args()

    if args.day == "all":
        sys.exit(cmd_all(args.year, args.bench, args.test))
    day = int(args.day)
    sys.exit(cmd_test(args.year, day) if args.test else cmd_day(args.year, day, args.bench))


if __name__ == "__main__":
    main()
