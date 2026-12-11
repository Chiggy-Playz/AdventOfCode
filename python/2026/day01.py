
from typing import TypeAlias

from utils.input_manager import get_input
from utils.stats import benchmark
from utils.timing import timeit

InputType: TypeAlias = list[str]


def part1(lines: InputType):
    counts = {}
    for line in lines:
        counts[line] = counts.get(line, 0) + 1 
    top3 = (int(x[0]) for x in sorted(counts.items(), key=lambda x: x[1], reverse=True))
    return next(top3) * next(top3) * next(top3)


def part2(lines: InputType):
    counts = {}
    for line in lines:
        counts[line] = counts.get(line, 0) + 1 
    top3 = (int(x[0]) for x in sorted(counts.items(), key=lambda x: x[1]))
    return next(top3) * next(top3) * next(top3)


def main(lines: InputType):
    with timeit("Part 1"):
        p1 = part1(lines)
    print(p1)
    with timeit("Part 2"):
        p2 = part2(lines)
    print(p2)


if __name__ == "__main__":
    lines = get_input(testing=False)
    main(lines)
    benchmark(main, lines)
