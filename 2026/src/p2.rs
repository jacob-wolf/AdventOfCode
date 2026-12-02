use advent_of_code_2026::{read_file, Part, Which};
use std::collections::HashMap;

pub fn p2(choice: Which, part: Part) {
    let file_data: String = read_file(2, choice, None);
    let now = std::time::SystemTime::now();
    match part {
        Part::One => part1(&file_data),
        Part::Two => part2(&file_data),
    };
    match now.elapsed() {
        Ok(elapsed) => println!("Runtime: {} microseconds", elapsed.as_micros()),
        _ => panic!(),
    }
}

fn color_to_idx(c: &char) -> isize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

fn distance(start: isize, end: isize) -> isize {
    if start >= end {
        6 + end - start
    } else {
        end - start
    }
}

fn part1(data: &str) {
    let mut curr_state: isize = 0;
    data.chars()
        .map(|c| color_to_idx(&c))
        .for_each(|next_step| {
            curr_state += distance(curr_state % 6, next_step);
        });

    println!("{curr_state}");
}

fn part2(data: &str) {
    // to maximize cycle through the list of colors in reverse order, but with r first for maximum first step
    // Should look something like rrrr...vvv...bbb...ggg...yyy...ooo...

    let mut map: HashMap<isize, isize> = HashMap::new();

    // count number of instances of each color
    data.chars().for_each(|c| {
        let col = color_to_idx(&c);
        let val = match map.get(&col) {
            None => 0,
            Some(v) => *v,
        };
        map.insert(col, val + 1);
    });

    // counting steps within color groups
    // 6 * number of transition steps (count - 1) within the group
    // special case r: start at r (k variable = 0), add an additional step.
    let mut ans = 6
        * (map
            .iter()
            .map(|(k, v)| if *k != 0 { *v - 1 } else { *v })
            .sum::<isize>());

    // counting steps between color groups
    // grab sorted list of colors present in instructions
    let mut keys = map.keys().collect::<Vec<&isize>>();
    keys.sort();

    // reverse the order (descending now) and cycle through list, (r is the first element)
    keys = keys
        .iter()
        .rev()
        .cycle()
        .skip(keys.len() - 1)
        .take(keys.len())
        .map(|k| *k)
        .collect::<Vec<&isize>>();

    // using adjacent pairs in the list add the necessary distance for transition steps between colors
    keys.windows(2).for_each(|key_pair| {
        let q = distance(*key_pair[0], *key_pair[1]);
        ans += q;
    });

    println!("{ans}");
}
