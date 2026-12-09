use advent_of_code_2026::{read_file, Part, Which};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn p6(choice: Which, part: Part) {
    let file_data: String = read_file(6, choice, Some(part));
    let now = std::time::SystemTime::now();
    match part {
        Part::One => part1(&file_data),
        Part::Two => part2(&file_data, choice),
    };
    match now.elapsed() {
        Ok(elapsed) => println!("Runtime: {} microseconds", elapsed.as_micros()),
        _ => panic!(),
    }
}

fn diagonal_reflection(t: &(isize, isize)) -> (isize, isize) {
    (t.1, t.0)
}

fn off_diagonal_reflection(t: &(isize, isize)) -> (isize, isize) {
    (-t.1, -t.0)
}

fn clockwise_90(t: &(isize, isize)) -> (isize, isize) {
    (t.1, -t.0)
}

fn clockwise_270(t: &(isize, isize)) -> (isize, isize) {
    (-t.1, t.0)
}

fn y_axis_ref(t: &(isize, isize)) -> (isize, isize) {
    (-t.0, t.1)
}

fn x_axis_ref(t: &(isize, isize)) -> (isize, isize) {
    (t.0, -t.1)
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
fn part2(data: &str, choice: Which) {
    // need to choose the grid orientation that creates the relative positioning of the nodes
    // can use the corners and edges to create a two dimensional matrix, then perform rotations, reflections and translations on the matrix to find the correct orientation and position.

    // grab all the edge definitions
    let mut edges: HashSet<(usize, usize)> = HashSet::new();
    data.split("\n\n").nth(0).unwrap().lines().for_each(|line| {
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

    // create an entry for every node with an edge count and list of neighboring nodes

    let mut node_to_edges: HashMap<usize, (usize, HashSet<usize>)> = HashMap::new();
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

    let mut grid_map: HashMap<usize, (usize, usize)> = HashMap::new();
    // pick an arbitrary corner point as the starting point (2 neighboring nodesz)
    let starting_point: (&usize, &(usize, HashSet<usize>)) = node_to_edges
        .iter()
        .filter(|item| item.1 .0 < 3)
        .clone()
        .nth(0)
        .unwrap();

    // using vec deque to ensure grid is populated left to right and top to bottom by pushing front and popping back
    let mut to_handle: VecDeque<(usize, (&usize, &(usize, HashSet<usize>)))> = VecDeque::new();
    to_handle.push_front((*starting_point.0, starting_point));

    while !to_handle.is_empty() {
        let (from, (curr, (edge_count, set))) = to_handle.pop_back().unwrap();

        if grid_map.contains_key(curr) {
            continue;
        }
        // if it's the first point (special case for seeding the grid and defining my orientation)
        if from == *curr {
            // this is the first corner, let's define it as 0,0
            grid_map.insert(*curr, (0, 0));

            // add the first two neighbors as well.
            let primary_neighbor_displacements = [(1, 0), (0, 1)];
            for (idx, neighbor_id) in set.iter().enumerate() {
                let (_neighbor_edge_count, neighbor_edges_set) =
                    node_to_edges.get(neighbor_id).unwrap();
                grid_map.insert(*neighbor_id, primary_neighbor_displacements[idx]);

                for n in neighbor_edges_set.iter() {
                    let to_push_neighbor = node_to_edges.get(n).unwrap();
                    to_handle.push_front((*neighbor_id, (n, to_push_neighbor)));
                }
            }
            continue;
        }

        let from_point = grid_map.get(&from).unwrap();
        if *edge_count < 4 {
            // top or bottom edge
            let curr_point = if from_point.0 == 0 || from_point.0 == square_dim - 1 {
                (from_point.0, from_point.1 + 1)
            }
            // left or right edge
            else if from_point.1 == 0 || from_point.1 == square_dim - 1 {
                (from_point.0 + 1, from_point.1)
            } else {
                // coming from the bulk ("from" neighbor is not along an edge)
                // need to determine whether col + 1 or row + 1 from the bulk neighbor
                // use a second neighbor and take the max of the row and col.

                // guaranteed to have at two neighbors after seeding if it is not along an edge
                // guaranteed for the two neighbors to be above and left of the curr node

                let r_max = set
                    .iter()
                    .filter_map(|i| grid_map.get(i))
                    .map(|i| i.0)
                    .max()
                    .unwrap();

                let c_max = set
                    .iter()
                    .filter_map(|i| grid_map.get(i))
                    .map(|i| i.1)
                    .max()
                    .unwrap();

                (r_max, c_max)
            };
            grid_map.insert(*curr, curr_point);
        } else {
            // body point
            // same reasoning as edge point coming from the bulk
            // guaranteed to have at two neighbors after seeding if it is not along an edge
            // guaranteed for the two neighbors to be above and left of the curr node
            let r_max = set
                .iter()
                .filter_map(|i| grid_map.get(i))
                .map(|i| i.0)
                .max()
                .unwrap();

            let c_max = set
                .iter()
                .filter_map(|i| grid_map.get(i))
                .map(|i| i.1)
                .max()
                .unwrap();
            grid_map.insert(*curr, (r_max, c_max));
        }

        for neighbor in set.iter().filter(|item| grid_map.get(*item) == None) {
            to_handle.push_front((*curr, (neighbor, node_to_edges.get(&neighbor).unwrap())));
        }
    }

    // grab the reference points
    let orientation_points = data
        .split("\n\n")
        .nth(1)
        .unwrap()
        .lines()
        .map(|line| {
            line.split(',')
                .map(|i| i.parse::<usize>().unwrap())
                .collect::<Vec<usize>>()
        })
        .collect::<Vec<Vec<usize>>>();

    // now we've got the grid determined use the orientation points to determine which transformations if any are necessary.
    let target_point_1 = (orientation_points[0][0], orientation_points[0][1]);
    let target_point_2 = (orientation_points[1][0], orientation_points[1][1]);
    let target_point_3 = (orientation_points[2][0], orientation_points[2][1]);

    let point_1 = grid_map.get(&1).unwrap().clone();
    let point_2 = grid_map.get(&2).unwrap().clone();
    let point_3 = grid_map.get(&3).unwrap().clone();

    // compute the sets of displacement vectors

    let real_1_2 = (
        target_point_2.0 as isize - target_point_1.0 as isize,
        target_point_2.1 as isize - target_point_1.1 as isize,
    );
    let curr_1_2 = (
        point_2.0 as isize - point_1.0 as isize,
        point_2.1 as isize - point_1.1 as isize,
    );

    let real_1_3 = (
        target_point_3.0 as isize - target_point_1.0 as isize,
        target_point_3.1 as isize - target_point_1.1 as isize,
    );
    let curr_1_3 = (
        point_3.0 as isize - point_1.0 as isize,
        point_3.1 as isize - point_1.1 as isize,
    );

    let real_2_3 = (
        target_point_3.0 as isize - target_point_2.0 as isize,
        target_point_3.1 as isize - target_point_2.1 as isize,
    );
    let curr_2_3 = (
        point_3.0 as isize - point_2.0 as isize,
        point_3.1 as isize - point_2.1 as isize,
    );

    // will need to perform a symmetry operation on the 2d grid then transform it

    // 8 possible symmetric transformations for D4 symmetry group
    // 4 rotations 90 degree increments and 4 reflections (cartesian axes and diagonals)

    if real_1_2 == curr_1_2 && real_1_3 == curr_1_3 && real_2_3 == curr_2_3 {
        // 0 deg rotation (do nothing)
    } else if clockwise_90(&real_1_2) == curr_1_2
        && clockwise_90(&real_1_3) == curr_1_3
        && clockwise_90(&real_2_3) == curr_2_3
    {
        // 90 deg clockwise (diagonal_reflection rows and cols, then reverse the new rows)
        for (key, value) in grid_map.clone() {
            grid_map.insert(key, (square_dim - 1 - value.1, value.0));
        }
        println!("Diagonal_reflection Neg x")
    } else if y_axis_ref(&x_axis_ref(&real_1_2)) == curr_1_2
        && y_axis_ref(&x_axis_ref(&real_1_3)) == curr_1_3
        && y_axis_ref(&x_axis_ref(&real_2_3)) == curr_2_3
    {
        // 180 deg rotation (reverse rows and reverse cols)
        for (key, value) in grid_map.clone() {
            grid_map.insert(key, (square_dim - 1 - value.0, square_dim - 1 - value.1));
        }
    } else if clockwise_270(&real_1_2) == curr_1_2
        && clockwise_270(&real_1_3) == curr_1_3
        && clockwise_270(&real_2_3) == curr_2_3
    {
        // 270 deg rotation (diagonal_reflection rows and cols, then reverse the new cols)
        for (key, value) in grid_map.clone() {
            grid_map.insert(key, (value.1, square_dim - 1 - value.0));
        }
    } else if diagonal_reflection(&real_1_2) == curr_1_2
        && diagonal_reflection(&real_1_3) == curr_1_3
        && diagonal_reflection(&real_2_3) == curr_2_3
    {
        // reflect about main diagonal
        for (key, value) in grid_map.clone() {
            grid_map.insert(key, (value.1, value.0));
        }
    } else if off_diagonal_reflection(&real_1_2) == curr_1_2
        && off_diagonal_reflection(&real_1_3) == curr_1_3
        && off_diagonal_reflection(&real_2_3) == curr_2_3
    {
        // reflect about off diagonal
        for (key, value) in grid_map.clone() {
            grid_map.insert(key, (square_dim - value.1, square_dim - value.0));
        }
    } else if y_axis_ref(&real_1_2) == curr_1_2
        && y_axis_ref(&real_1_3) == curr_1_3
        && y_axis_ref(&real_2_3) == curr_2_3
    {
        // y axis reflection (row order reversed)
        for (key, value) in grid_map.clone() {
            grid_map.insert(key, (square_dim - 1 - value.0, value.1));
        }
    } else if x_axis_ref(&real_1_2) == curr_1_2
        && x_axis_ref(&real_1_3) == curr_1_3
        && x_axis_ref(&real_2_3) == curr_2_3
    {
        // x axis reflection (columns order reversed)
        for (key, value) in grid_map.clone() {
            grid_map.insert(key, (value.0, square_dim - 1 - value.1));
        }
    }

    // With the identical grid layout transform it so that the points align with the reference given
    let new_point_1 = grid_map.get(&1).unwrap().clone();

    let displacement = (
        target_point_1.0 as isize - new_point_1.0 as isize,
        target_point_1.1 as isize - new_point_1.1 as isize,
    );

    let answer_node = match choice {
        Which::Test => 7,
        Which::Real => 2026,
    };

    let ans = grid_map.get(&answer_node).unwrap();

    println!(
        "{},{}",
        ans.0 as isize + displacement.0,
        ans.1 as isize + displacement.1
    );
}
