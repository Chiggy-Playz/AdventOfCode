use std::collections::{BinaryHeap, HashMap};

pub fn part1(lines: &[&str]) -> String {
    let mut map: HashMap<&str, i32> = HashMap::new();
    let mut heap: BinaryHeap<(i32, &str)> = BinaryHeap::new();

    for line in lines {
        *map.entry(line).or_insert(0) += 1;
    }

    for (line, count) in map.iter() {
        heap.push((*count, line));
    }

    let mut result: i32 = 1;

    for _ in 0..3 {
        let (_, num) = heap.pop().unwrap();
        result *= num.parse::<i32>().unwrap();
    }

    result.to_string()
}

pub fn part2(lines: &[&str]) -> String {
    let mut map: HashMap<&str, i32> = HashMap::new();
    let mut heap = BinaryHeap::new();

    for line in lines {
        *map.entry(line).or_insert(0) -= 1;
    }

    for (line, count) in map.iter() {
        heap.push((*count, line));
    }
    let mut result: i64 = 1;

    for _ in 0..3 {
        let (_, num) = heap.pop().unwrap();
        result *= num.parse::<i64>().unwrap();
    }

    result.to_string()
}
