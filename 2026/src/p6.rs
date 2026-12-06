use advent_of_code_2026::{read_file, Part, Which};
use std::collections::{HashMap, HashSet};

pub fn p6(choice: Which, part: Part) {
    let file_data: String = read_file(6, choice, Some(part));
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
    //square grid of light locations, forms a graph with non-directional vertices
    // objective: find the center of the graph

    // edges and corners are quick to identify they have 3 and 2 cxns respectively,

    // know that the graph makes a square.

    // perhaps can do an inwards spiral to determine the center
    let mut edges: HashSet<(usize, usize)> = HashSet::new();
    let mut node_to_edges: HashMap<usize, (usize, HashSet<usize>)> = HashMap::new();
    data.lines().for_each(|line| {
        let left_node = line.split('-').nth(0).unwrap().parse::<usize>().unwrap();
        let right_node_list = line
            .split('-')
            .nth(1)
            .unwrap()
            .split(',')
            .map(|item| item.parse::<usize>().unwrap())
            .collect::<Vec<usize>>();
        for right_node in right_node_list {
            edges.insert((left_node, right_node));
            edges.insert((right_node, left_node));
        }
    });

    for edge in edges {
        let (c, mut set): (usize, HashSet<usize>) = match node_to_edges.get(&edge.0) {
            Some((c, set)) => (*c, set.clone()),
            None => (0 as usize, HashSet::new()),
        };
        set.insert(edge.1);
        node_to_edges.insert(edge.0, (c + 1, set));
    }

    // I'll iterate through all the < 4 edge counts (corners and edges)
    // I'll remove the lights and then I'll also delete the edges from the data
    // I'll keep iterating until I only have one node left

    while node_to_edges.len() > 1 {
        node_to_edges
            .clone()
            .iter()
            .filter(|item| item.1 .0 < 4)
            .for_each(|(node, (_, edges))| {
                // for each node attached to the current edge/corner node
                for edge in edges {
                    match node_to_edges.get(edge) {
                        Some((right_count, right_edges)) => {
                            let mut new_right_edges = right_edges.clone();
                            new_right_edges.remove(node);
                            node_to_edges.insert(*edge, (right_count - 1, new_right_edges));
                        }
                        None => (),
                    };
                }
                node_to_edges.remove(node);
            });
    }
    println!("{:?}", node_to_edges.iter().nth(0).unwrap().0)
}
fn part2(data: &str) {
    // need to choose the grid orientation that creates the relative positioning of the nodes
    // can use the corners and edges to create a two dimensional matrix, then perform rotations and flips on the matrix to find the correct orientation.

    let mut edges: HashSet<(usize, usize)> = HashSet::new();
    let mut node_to_edges: HashMap<usize, (usize, HashSet<usize>)> = HashMap::new();
    println!("{:?}", data.split("\r\n\r\n").nth(1));
    data.split("\r\n\r\n")
        .nth(0)
        .unwrap()
        .lines()
        .for_each(|line| {
            let left_node = line.split('-').nth(0).unwrap().parse::<usize>().unwrap();
            let right_node_list = line
                .split('-')
                .nth(1)
                .unwrap()
                .split(',')
                .map(|item| item.parse::<usize>().unwrap())
                .collect::<Vec<usize>>();
            for right_node in right_node_list {
                edges.insert((left_node, right_node));
                edges.insert((right_node, left_node));
            }
        });

    for edge in edges {
        let (c, mut set): (usize, HashSet<usize>) = match node_to_edges.get(&edge.0) {
            Some((c, set)) => (*c, set.clone()),
            None => (0 as usize, HashSet::new()),
        };
        set.insert(edge.1);
        node_to_edges.insert(edge.0, (c + 1, set));
    }

    // define the grid size it should be a square so take square root of node count for side length
    let square_dim = node_to_edges.len().isqrt();

    let mut grid: Vec<Vec<usize>> = vec![vec![0; square_dim]; square_dim];
    // populate the grid starting with one corner and working inward
    
}
