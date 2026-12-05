use advent_of_code_2026::{read_file, Part, Which};
use std::collections::{HashMap, HashSet};

pub fn p4(choice: Which, part: Part) {
    let file_data: String = read_file(4, choice, None);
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Barcode {
    R,
    O,
    Y,
    G,
    B,
    V,
    Q,
}

fn part1(data: &str) {
    // can be roygbv? ? means unknown. Find shortest possible repeating sequence that can match the string
    let mut barcodes: Vec<Vec<Barcode>> = vec![];

    data.lines().for_each(|line| {
        barcodes.push(
            line.chars()
                .map(|c| match c {
                    'r' => Barcode::R,
                    'o' => Barcode::O,
                    'y' => Barcode::Y,
                    'g' => Barcode::G,
                    'b' => Barcode::B,
                    'v' => Barcode::V,
                    '?' => Barcode::Q,
                    _ => panic!(),
                })
                .collect::<Vec<Barcode>>(),
        );
    });

    let mut count = 0;
    for barcode in barcodes {
        let code_set: HashSet<Barcode> =
            HashSet::from_iter(barcode.iter().cloned().filter(|item| *item != Barcode::Q));

        if code_set.len() <= 1 {
            count += 1;
            continue;
        }

        let mut shortest_pattern_found: Option<usize> = None;
        let mut patterns_to_check: Vec<Vec<Barcode>> = code_set
            .iter()
            .map(|item| vec![*item])
            .collect::<Vec<Vec<Barcode>>>();

        while !patterns_to_check.is_empty() {
            let pattern = patterns_to_check.pop().unwrap();

            match shortest_pattern_found {
                Some(l) => {
                    if pattern.len() >= l {
                        continue;
                    }
                }
                None => {}
            };

            let mut pattern_works = true;
            let mut pattern_cant_work = false;

            for (code_idx, code) in barcode.iter().enumerate() {
                if *code == Barcode::Q || pattern[code_idx % pattern.len()] == *code {
                    // working
                    continue;
                }

                pattern_works = false;
                if code_idx < pattern.len() {
                    pattern_cant_work = true;
                }
                break;
            }

            if pattern_cant_work {
                continue;
            }

            if pattern_works {
                let new_shortest = match shortest_pattern_found {
                    None => Some(pattern.len()),
                    Some(p) => {
                        if p > pattern.len() {
                            Some(pattern.len())
                        } else {
                            shortest_pattern_found
                        }
                    }
                };
                shortest_pattern_found = new_shortest;
                continue;
            }

            if pattern.len() == barcode.len() {
                // this route is a dead end
                continue;
            }

            for code in code_set.iter() {
                let mut new_pattern = pattern.clone();
                new_pattern.push(*code);
                patterns_to_check.push(new_pattern);
            }
        }
        count += match shortest_pattern_found {
            Some(c) => c,
            None => panic!("{:?} didn't find any solution?", barcode),
        }
    }

    println!("{count}");
}

fn part2(data: &str) {
    // Sol'n above is great for short strings, but blows up like O(6^n) and will not work for p2
    // if an instruction pattern is going to work, every length(pattern) in the barcode there will need to be the same character or a q

    // can find out what the length will need to be based on the smallest mod number that works

    let barcode = data
        .chars()
        .filter(|c| *c != '\n' && *c != '\r') // windows tax
        .map(|c| match c {
            'r' => Barcode::R,
            'o' => Barcode::O,
            'y' => Barcode::Y,
            'g' => Barcode::G,
            'b' => Barcode::B,
            'v' => Barcode::V,
            '?' => Barcode::Q,
            _ => panic!(),
        })
        .collect::<Vec<Barcode>>();

    let code_set: HashSet<Barcode> =
        HashSet::from_iter(barcode.iter().cloned().filter(|item| *item != Barcode::Q));
    if code_set.len() <= 1 {
        println!("1");
        return;
    }
    let mut pattern_length = code_set.len();
    loop {
        let mut idx_map: HashMap<usize, Barcode> = HashMap::new();
        let mut found_match = true;
        for (idx, code) in barcode.iter().enumerate() {
            if *code == Barcode::Q {
                continue;
            }
            match idx_map.get(&{ idx % pattern_length }) {
                Some(b) => {
                    if b == code {
                        continue;
                    }
                    found_match = false;
                    pattern_length += 1;
                    break;
                }
                None => {
                    idx_map.insert(idx % pattern_length, *code);
                }
            }
        }

        if found_match {
            break;
        }
    }

    println!("{pattern_length}");
}
