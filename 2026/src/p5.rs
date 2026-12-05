use advent_of_code_2026::{read_file, Part, Which};
use std::collections::HashSet;

pub fn p5(choice: Which, part: Part) {
    let file_data: String = read_file(5, choice, None);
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
#[derive(Debug, Clone, Copy)]
enum ButtonType {
    Num,  //append num
    Mult, // mult by num
    Div,  // div by num round down
    Rep,  // replace instances of num A with num B
    Oct,  // Octal Repr
    Del,  // remove rightmost num
}
#[derive(Debug, Clone, Copy)]
struct Button {
    typ: ButtonType,
    val1: Option<usize>,
    val2: Option<usize>,
}

fn read_button(button_info: &str) -> Button {
    // lazy parsing logic:
    if button_info.starts_with('/') {
        let num_str = button_info.chars().skip(1).collect::<String>();
        let num = num_str.parse::<usize>().unwrap();
        Button {
            typ: ButtonType::Div,
            val1: Some(num),
            val2: None,
        }
    } else if button_info.starts_with('*') {
        let num_str = button_info.chars().skip(1).collect::<String>();
        let num = num_str.parse::<usize>().unwrap();
        Button {
            typ: ButtonType::Mult,
            val1: Some(num),
            val2: None,
        }
    } else if button_info.eq("oct") {
        Button {
            typ: ButtonType::Oct,
            val1: None,
            val2: None,
        }
    } else if button_info.eq("bksp") {
        Button {
            typ: ButtonType::Del,
            val1: None,
            val2: None,
        }
    } else if button_info.contains("->") {
        let num_strs = button_info.split("->").collect::<Vec<&str>>();
        let num1 = num_strs[0].parse::<usize>().unwrap();
        let num2 = num_strs[1].parse::<usize>().unwrap();
        Button {
            typ: ButtonType::Rep,
            val1: Some(num1),
            val2: Some(num2),
        }
    } else {
        let num = button_info.parse::<usize>().unwrap();
        Button {
            typ: ButtonType::Num,
            val1: Some(num),
            val2: None,
        }
    }
}

fn press_button(starting_num: usize, button: Button) -> usize {
    match button.typ {
        ButtonType::Num => starting_num * 10 + button.val1.unwrap(),
        ButtonType::Mult => button.val1.unwrap() * starting_num,
        ButtonType::Div => starting_num / button.val1.unwrap(),
        ButtonType::Rep => starting_num
            .to_string()
            .replace(
                &button.val1.unwrap().to_string(),
                &button.val2.unwrap().to_string(),
            )
            .parse::<usize>()
            .unwrap(),
        ButtonType::Oct => format!("{starting_num:o}").parse::<usize>().unwrap(),
        ButtonType::Del => starting_num / 10,
    }
}

fn part1(data: &str) {
    let mut buttons: Vec<Button> = vec![];
    data.split_whitespace().for_each(|button| {
        let button_info = button
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap();

        buttons.push(read_button(button_info));
    });

    // what nums can I reach with at most 3 button presses starting with the number 0

    let mut seen_nums: HashSet<usize> = HashSet::new();
    let starting_state = 0;

    let mut states_to_check: Vec<(usize, usize)> = vec![(0, starting_state)];

    while !states_to_check.is_empty() {
        let (steps_taken, curr_num) = states_to_check.pop().unwrap();

        seen_nums.insert(curr_num);
        if steps_taken >= 3 {
            continue;
        }
        // press all the buttons!
        for button in buttons.iter() {
            let next_num = press_button(curr_num, *button);
            states_to_check.push((steps_taken + 1, next_num));
        }
    }

    let ans = seen_nums.iter().sum::<usize>();
    println!("{ans}");
}

fn part2(data: &str) {
    // unlimited presses, skip anything above 9999
    let mut buttons: Vec<Button> = vec![];
    data.split_whitespace().for_each(|button| {
        let button_info = button
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap();

        buttons.push(read_button(button_info));
    });

    // what nums can I reach with at most 3 button presses starting with the number 0

    let mut seen_nums: HashSet<usize> = HashSet::new();
    let starting_state = 0;

    let mut states_to_check: Vec<usize> = vec![starting_state];

    while !states_to_check.is_empty() {
        let curr_num = states_to_check.pop().unwrap();
        // can skip seen nums
        if seen_nums.contains(&curr_num) {
            continue;
        }
        seen_nums.insert(curr_num);
        for button in buttons.iter() {
            let next_num = press_button(curr_num, *button);
            if next_num < 10_000 {
                states_to_check.push(next_num);
            }
        }
    }
    let ans = seen_nums.iter().sum::<usize>();
    println!("{ans}");
}
