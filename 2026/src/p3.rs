use advent_of_code_2026::{read_file, Part, Which};

pub fn p3(choice: Which, part: Part) {
    let file_data: String = read_file(3, choice, None);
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

fn part1(_data: &str) {
    todo!()
}

fn part2(_data: &str) {
    todo!()
}
