pub fn part1(lines: &[&str]) -> String {
    // Inputs are like 3 digits so we can just have an array L M A O

    let mut arr = [0; 1000];

    for line in lines {
        arr[line.parse::<usize>().unwrap()] += 1;
    }

    // (count, value), kept sorted biggest first. Tuples compare count, then value.
    let mut top = [(0, 0); 3];

    for (value, &count) in arr.iter().enumerate() {
        let entry = (count, value);
        if entry > top[2] {
            top[2] = entry;
            if top[2] > top[1] {
                top.swap(1, 2);
            }
            if top[1] > top[0] {
                top.swap(0, 1);
            }
        }
    }

    let result: usize = top.iter().map(|&(_, value)| value).product();
    result.to_string()
}

pub fn part2(lines: &[&str]) -> String {
    // Inputs are like 3 digits so we can just have an array L M A O

    let mut arr = [0; 1000];

    for line in lines {
        arr[line.parse::<usize>().unwrap()] -= 1;
    }

    // (count, value), kept small first. Tuples compare count, then value.
    let mut top = [(-1000, 1000); 3];

    for (value, &count) in arr.iter().enumerate() {
        if count == 0 {
            continue;
        }
        let entry = (count, value);
        if entry > top[2] {
            top[2] = entry;
            if top[2] > top[1] {
                top.swap(1, 2);
            }
            if top[1] > top[0] {
                top.swap(0, 1);
            }
        }
    }

    let result: usize = top.iter().map(|&(_, value)| value).product();
    result.to_string()
}
