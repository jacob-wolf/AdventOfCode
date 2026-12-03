use advent_of_code_2026::{read_file, Part, Which};
use std::collections::{BTreeSet, HashSet};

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

fn part1(data: &str) {
    let mut coords: Vec<(usize, usize)> = vec![];
    let mut coords_set: HashSet<(usize, usize)> = HashSet::new();

    data.lines().enumerate().for_each(|(row, line)| {
        line.chars().enumerate().for_each(|(col, c)| match c {
            '#' => {
                coords.push((row, col));
                coords_set.insert((row, col));
            }
            _ => {}
        });
    });
    // square (r1, c1) -> (r1+a,c1) -> (r1 + a, c1 +/- a) -> (r1, c1 +/- a)

    // since starting with the top left then moving right then down,
    // only need to check moving right in the row and moving down in the col

    let mut square_count = 0;

    for (idx, coord) in coords.iter().enumerate() {
        let mut n = 1;
        while idx < coords.len() - n && coords[idx + n].0 == coord.0 {
            let dim = coords[idx + n].1 - coord.1;
            if coords_set.contains(&(coord.0 + dim, coord.1))
                && coords_set.contains(&(coord.0 + dim, coord.1 + dim))
            {
                square_count += 1;
            }
            n += 1;
        }
    }

    println!("{square_count}");
}

fn part2(data: &str) {
    let mut coords: Vec<(isize, isize)> = vec![];
    let mut coords_set: HashSet<(isize, isize)> = HashSet::new();
    // using isize to prevent overflow subtraction later on
    data.lines().enumerate().for_each(|(row, line)| {
        line.chars().enumerate().for_each(|(col, c)| match c {
            '#' => {
                coords.push((row as isize, col as isize));
                coords_set.insert((row as isize, col as isize));
            }
            _ => {}
        });
    });
    // now squares can be rotated

    // need to track the dim using a coord pair (dr, dc)

    // since reading corners top to bottom left to right, search for potential corners rightward and below (larger col, larger row), use a set to track found squares
    // use BTreeSet for inner set because it impls Hash Trait because it impls Ord. Tuples impl Ord as well. Coordinate tuples stored as an sorted list for easy comparison
    let mut squares_found: HashSet<BTreeSet<(isize, isize)>> = HashSet::new();

    for (idx, coord) in coords.iter().enumerate() {
        let mut n = 1;

        while idx < coords.len() - n {
            if coords[idx + n].1 < coord.1 {
                // can skip all of these only look for rightward corners to pick a second corner
                n += 1;
                continue;
            }

            let delta = (coords[idx + n].0 - coord.0, coords[idx + n].1 - coord.1);

            // have two potential corners r1,c1 & (r1 + delta0, c1 + delta1)
            // search coords set for (r1 + delta0 + delta1, c1 + delta1 - delta0) & (r1 + delta1, c1 - delta0)

            if coords_set.contains(&(coord.0 + delta.1, coord.1 - delta.0))
                && coords_set.contains(&(coord.0 + delta.0 + delta.1, coord.1 + delta.1 - delta.0))
            {
                squares_found.insert(BTreeSet::from([
                    (coord.0, coord.1),
                    (coord.0 + delta.0, coord.1 + delta.1),
                    (coord.0 + delta.1, coord.1 - delta.0),
                    (coord.0 + delta.0 + delta.1, coord.1 + delta.1 - delta.0),
                ]));
            }

            n += 1;
        }
    }

    println!("{}", squares_found.len());
}
