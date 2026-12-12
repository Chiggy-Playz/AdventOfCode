from collections import Counter
from typing import TypeAlias

from utils.input_manager import get_input
from utils.stats import benchmark
from utils.timing import timeit

InputType: TypeAlias = list[str]


def part1(lines: InputType):
    most_common = Counter(lines).most_common(3)

    result = 1
    for x, i in most_common:
        result *= int(x)

    return result


def part2(lines: InputType):
    most_common = Counter(lines).most_common()[:-4:-1]

    result = 1
    for x, i in most_common:
        result *= int(x)

    return result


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
