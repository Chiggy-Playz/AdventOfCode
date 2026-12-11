from typing import TypeAlias

from utils.input_manager import get_input
from utils.stats import benchmark
from utils.timing import timeit

InputType: TypeAlias = str
PATTERN = {char: pos for pos, char in enumerate("roygbv", start=1)}


def part1(data: InputType):

    current = "r"
    result = 0
    for char in data.strip():
        if char == current:
            result += 6
        else:
            diff = PATTERN[char] - PATTERN[current]
            result += diff if diff > 0 else 6 + diff

        current = char
    return result


def part2(program: InputType):
    program = program.strip()
    current = "r"
    result = 0
    counts = {}
    for char in program:
        counts[char] = counts.get(char, 0) + 1

    while counts:
        if current in counts:
            result += 6 * counts[current]
            counts.pop(current)
            continue

        best_move, max_dist = "", 0
        for char in counts:
            diff = PATTERN[char] - PATTERN[current]
            if diff < 0:
                diff += 6

            if diff > max_dist:
                best_move = char
                max_dist = diff

        current = best_move
        result += max_dist
        counts[current] -= 1
        if counts[current] < 1:
            counts.pop(current)

    return result


def main(lines: InputType):
    with timeit("Part 1"):
        p1 = part1(lines)
    print(p1)
    with timeit("Part 2"):
        p2 = part2(lines)
    print(p2)


if __name__ == "__main__":
    lines = get_input(testing=False, lines=False)
    main(lines)
    benchmark(main, lines)
