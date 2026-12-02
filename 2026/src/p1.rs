use advent_of_code_2026::{read_file, Part, Which};
use std::collections::HashMap;

pub fn p1(choice: Which, part: Part) {
    let file_data: String = read_file(1, choice, None);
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

fn part1(data: &str) {
    let mut map: HashMap<i32, i32> = HashMap::new();
    // count occurrences for each value
    data
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .for_each(|id| {
            let curr_val = match map.get(&id) {
                Some(val) => *val,
                None => 0,
            };
            map.insert(id, curr_val + 1);
        });
    
    // sort the ids found in descending order based on count
    let mut sort_list = map.iter().collect::<Vec<(&i32, &i32)>>();
    sort_list.sort_by(|(_, v1), (_, v2)| {
        // descending order sort
        if **v2 > **v1 {
            std::cmp::Ordering::Greater
        } else if **v2 < **v1 {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Equal
        }
    });
    
    // product of first 3 values
    let ans1 = sort_list.iter().take(3).map(|(k, _)| **k).product::<i32>();
    println!("{}", ans1);
}

fn part2(data: &str) {
    // same as above, reverse sort order to get fewest occurences
    let mut map: HashMap<i32, i32> = HashMap::new();

    data
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .for_each(|id| {
            let curr_val = match map.get(&id) {
                Some(val) => *val,
                None => 0,
            };
            map.insert(id, curr_val + 1);
        });

    let mut sort_list = map.iter().collect::<Vec<(&i32, &i32)>>();
    sort_list.sort_by(|(_, v1), (_, v2)| {
        // ascending order sort
        if **v2 > **v1 {
            std::cmp::Ordering::Less
        } else if **v2 < **v1 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });

    let ans1 = sort_list.iter().take(3).map(|(k, _)| **k).product::<i32>();
    println!("{}", ans1);
}
