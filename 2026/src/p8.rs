use advent_of_code_2026::{read_file, Part, Which};

pub fn p8(choice: Which, part: Part) {
    let file_data: String = read_file(8, choice, None);
    match part {
        Part::One => part1(&file_data),
        Part::Two => part2(&file_data),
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

fn part2(_data: &str) {}
