use advent_of_code_2026::{read_file, Part, Which};

pub fn p8(choice: Which, part: Part) {
    let file_data: String = read_file(8, choice, None);
    let now = std::time::SystemTime::now();
    match part {
        Part::One => part1(&file_data),
        Part::Two => part2(&file_data),
    }
    match now.elapsed() {
        Ok(elapsed) => println!("Runtime: {} microseconds", elapsed.as_micros()),
        _ => panic!(),
    }
}

fn part1(data: &str) {
    let mut seed = data
        .lines()
        .nth(0)
        .unwrap()
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .to_string();
    let start = data
        .lines()
        .nth(1)
        .unwrap()
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();
    let len = data
        .lines()
        .nth(2)
        .unwrap()
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();

    let target_len = start + len;

    let mut iter_num = 1;

    while seed.len() < target_len {
        // take a slice from iter_num - 1 to iter_num - 1 + iter_num append it in reverse order
        let slice = seed
            .chars()
            .skip(iter_num - 1)
            .take(iter_num)
            .collect::<String>();

        for char_to_push in slice.chars().rev() {
            seed.push(char_to_push);
        }

        iter_num += 1;
    }

    let password = seed.chars().skip(start - 1).take(len).collect::<String>();
    println!("{password}");
}

fn part2(data: &str) {
    let seed = data
        .lines()
        .nth(0)
        .unwrap()
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .to_string();
    let start = data
        .lines()
        .nth(1)
        .unwrap()
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap()
        + 100_000_000_000_000;
    let len = data
        .lines()
        .nth(2)
        .unwrap()
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();

    let target_len = start + len - 1;

    let target_idx_list = (start - 1..target_len).collect::<Vec<usize>>();

    fn how_many_extension_steps(target_size: usize, seed_length: usize) -> (usize, usize) {
        let mut curr_size = seed_length;
        let mut step_count = 0;

        while curr_size < target_size {
            step_count += 1;
            curr_size += step_count;
        }
        (step_count, curr_size)
    }

    // work backwords given the idx, I can figure out which idx it copied from in a loop until the index it came from is in the original seed
    let mut original_seed_idxs = vec![];
    for index in target_idx_list {
        let mut curr_index = index;
        while curr_index >= seed.len() {
            // to get the curr_index had to run the extension algorithm {step_count} times resulting in curr_length >= curr_index + 1
            let (step_count, curr_length) = how_many_extension_steps(curr_index + 1, seed.len());
            // after {step_count - 1} steps I had length {curr_length} - {step_count}
            let copied_from_length = curr_length - step_count;

            // I took a slice from idx {step_count - 1} .. {2 * step_count - 1} (non-inclusive)
            // reversed the slice {2 * step_count - 2}..={step_count - 1} (inclusive)
            // starting from idx  2 * {step_count - 1} take ? steps to get the curr_idx

            // from the {copied_from_length} I took {curr_index - copied_from_length} steps to get to the curr_index

            let copied_from_idx = { 2 * step_count - 2 } + copied_from_length - curr_index;
            curr_index = copied_from_idx;
        }
        original_seed_idxs.push(curr_index);
    }
    //println!("{original_seed_idxs:?}");
    let ans = original_seed_idxs
        .iter()
        .map(|idx| seed.chars().skip(*idx).nth(0).unwrap())
        .collect::<String>();
    println!("{ans}");
}
