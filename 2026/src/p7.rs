use advent_of_code_2026::{read_file, Part, Which};
use std::collections::HashMap;

pub fn p7(choice: Which, part: Part) {
    let file_data: String = read_file(7, choice, None);
    let now = std::time::SystemTime::now();
    match part {
        Part::One => part1(&file_data),
        Part::Two => part2(&file_data),
    };
    match now.elapsed() {
        Ok(elapsed) => println!("Runtime: {} microseconds", elapsed.as_micros()),
        _ => part2_recursive(&file_data),
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum InfoType {
    At,
    From,
    Between,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Operation<'a> {
    t: InfoType,
    p: &'a str,
    l1: Option<&'a str>,
    l2: Option<&'a str>,
    n1: Option<isize>,
    n2: Option<isize>,
}

fn handle_operation(op: &Operation, node_map: &HashMap<&str, Operation>) -> (isize, isize) {
    match op.t {
        InfoType::At => (op.n1.unwrap(), op.n2.unwrap()),
        InfoType::From => {
            let from_node = node_map.get(&op.l1.unwrap()).unwrap();
            let from_node_location = handle_operation(from_node, node_map);
            (
                from_node_location.0 + op.n1.unwrap(),
                from_node_location.1 + op.n2.unwrap(),
            )
        }
        InfoType::Between => {
            let left_node = handle_operation(node_map.get(&op.l1.unwrap()).unwrap(), node_map);
            let right_node = handle_operation(node_map.get(&op.l2.unwrap()).unwrap(), node_map);
            (
                { left_node.0 + right_node.0 } / 2,
                { left_node.1 + right_node.1 } / 2,
            )
        }
    }
}

fn handle_operation_part_2(
    ops: &Vec<Operation>,
    node_map: &HashMap<&str, Vec<Operation>>,
) -> (isize, isize) {
    // now need to handle no direct instructions

    for op in ops {
        match op.t {
            InfoType::At => return (op.n1.unwrap(), op.n2.unwrap()),
            InfoType::From => {
                let target_node = op.l1.unwrap();
                let from_node_location = match node_map.get(&target_node) {
                    Some(direct_ops) => {
                        // direct information
                        handle_operation_part_2(direct_ops, node_map)
                    }
                    None => {
                        // no direct information
                        // do indirect
                        // find special instructions to decode (may be multiple let's try each of them until we get something)
                        let special_instructions_to_decode = node_map
                            .iter()
                            .filter(|(_direct_node, operations)| {
                                operations
                                    .iter()
                                    .any(|direct_node_op| direct_node_op.l1 == Some(target_node))
                            })
                            .flat_map(|(_direct_node, operations)| {
                                operations.iter().filter(|item| {
                                    item.l1 == Some(target_node) || item.l2 == Some(target_node)
                                })
                            })
                            .cloned()
                            .collect::<Vec<Operation>>();
                        let mut target_node_location = (-1, -1);
                        for special_instruction_to_decode in special_instructions_to_decode {
                            let special_node_location = &handle_operation_part_2(ops, node_map);
                            target_node_location = handle_inverted_operation(
                                &special_instruction_to_decode,
                                special_node_location,
                                target_node,
                                node_map,
                            );
                            break;
                        }
                        target_node_location
                    }
                };
                return (
                    from_node_location.0 + op.n1.unwrap(),
                    from_node_location.1 + op.n2.unwrap(),
                );
            }
            InfoType::Between => {
                let left_target_node = op.l1.unwrap();
                // grab the left node and the right node then average the 2
                let left_node = match node_map.get(&left_target_node) {
                    Some(left_node_ops) => handle_operation_part_2(left_node_ops, node_map),
                    None => {
                        let special_instructions_to_decode = node_map
                            .iter()
                            .filter(|(_direct_node, operations)| {
                                operations.iter().any(|direct_node_op| {
                                    direct_node_op.l1 == Some(left_target_node)
                                })
                            })
                            .flat_map(|(_direct_node, operations)| {
                                operations.iter().filter(|item| {
                                    item.l1 == Some(left_target_node)
                                        || item.l2 == Some(left_target_node)
                                })
                            })
                            .cloned()
                            .collect::<Vec<Operation>>();
                        let mut target_node_location = (-1, -1);
                        for special_instruction_to_decode in special_instructions_to_decode {
                            let special_node_location = &handle_operation_part_2(ops, node_map);
                            target_node_location = handle_inverted_operation(
                                &special_instruction_to_decode,
                                special_node_location,
                                left_target_node,
                                node_map,
                            );
                            break;
                        }
                        target_node_location
                    }
                };
                let right_target_node = op.l2.unwrap();
                let right_node = match node_map.get(&right_target_node) {
                    Some(right_node_ops) => handle_operation_part_2(right_node_ops, node_map),
                    None => {
                        let special_instructions_to_decode = node_map
                            .iter()
                            .filter(|(_direct_node, operations)| {
                                operations.iter().any(|direct_node_op| {
                                    direct_node_op.l1 == Some(right_target_node)
                                })
                            })
                            .flat_map(|(_direct_node, operations)| {
                                operations.iter().filter(|item| {
                                    item.l1 == Some(right_target_node)
                                        || item.l2 == Some(right_target_node)
                                })
                            })
                            .cloned()
                            .collect::<Vec<Operation>>();
                        let mut target_node_location = (-1, -1);
                        for special_instruction_to_decode in special_instructions_to_decode {
                            let special_node_location = &handle_operation_part_2(ops, node_map);
                            target_node_location = handle_inverted_operation(
                                &special_instruction_to_decode,
                                special_node_location,
                                right_target_node,
                                node_map,
                            );
                            break;
                        }
                        target_node_location
                    }
                };
                (
                    { left_node.0 + right_node.0 } / 2,
                    { left_node.1 + right_node.1 } / 2,
                )
            }
        };
    }
    todo!()
}

fn handle_inverted_operation(
    special_instruction_to_decode: &Operation,
    special_node_location: &(isize, isize),
    target_node: &str,
    node_map: &HashMap<&str, Vec<Operation>>,
) -> (isize, isize) {
    match special_instruction_to_decode.t {
        InfoType::At => panic!("This shouldn't be possible without an X AT method"),
        InfoType::From => {
            // the curr node is n1,n2 from target
            (
                special_node_location.0 - special_instruction_to_decode.n1.unwrap(),
                special_node_location.1 - special_instruction_to_decode.n2.unwrap(),
            )
        }
        InfoType::Between => {
            // the curr node is between target and some other node
            let other_node_label = if special_instruction_to_decode.l1.unwrap() == target_node {
                special_instruction_to_decode.l2.unwrap()
            } else {
                special_instruction_to_decode.l1.unwrap()
            };
            let other_node_location =
                handle_operation_part_2(node_map.get(other_node_label).unwrap(), &node_map);

            (
                2 * special_node_location.0 - other_node_location.0,
                2 * special_node_location.1 - other_node_location.1,
            )
        }
    }
}

fn part1(data: &str) {
    let mut node_map: HashMap<&str, Operation> = HashMap::new();

    data.lines().for_each(|line| {
        let label = line.split_whitespace().nth(0).unwrap();
        if line.contains(" at ") {
            let coord_pair = line
                .split_whitespace()
                .nth(3)
                .unwrap()
                .split(',')
                .map(|num| num.parse::<isize>().unwrap())
                .collect::<Vec<isize>>();
            node_map.insert(
                label,
                Operation {
                    p: label,
                    t: InfoType::At,
                    l1: None,
                    l2: None,
                    n1: Some(coord_pair[0]),
                    n2: Some(coord_pair[1]),
                },
            );
        } else if line.contains(" from ") {
            let from_label = line.split_whitespace().nth(4).unwrap();
            let displacement = line
                .split_whitespace()
                .nth(2)
                .unwrap()
                .split(',')
                .map(|num| num.parse::<isize>().unwrap())
                .collect::<Vec<isize>>();
            node_map.insert(
                label,
                Operation {
                    p: label,
                    t: InfoType::From,
                    l1: Some(from_label),
                    l2: None,
                    n1: Some(displacement[0]),
                    n2: Some(displacement[1]),
                },
            );
        } else if line.contains(" between ") {
            let label_a = line.split_whitespace().nth(3).unwrap();
            let label_b = line.split_whitespace().nth(5).unwrap();
            node_map.insert(
                label,
                Operation {
                    p: label,
                    t: InfoType::Between,
                    l1: Some(label_a),
                    l2: Some(label_b),
                    n1: None,
                    n2: None,
                },
            );
        } else {
            panic!("Not one of the three operations")
        }
    });
    let shovel_node = node_map.get(&"SHOVEL").unwrap().clone();
    let shovel_location = handle_operation(&shovel_node, &node_map);
    println!("{},{}", shovel_location.0, shovel_location.1)
}

fn part2_recursive(data: &str) {
    // now there can be indirect information about a node's location

    let mut node_map: HashMap<&str, Vec<Operation>> = HashMap::new();
    let mut special_instruction: Option<Operation> = None;
    // capture the special instruction (about x) separately as it must be duplicate
    data.lines().for_each(|line| {
        let label = line.split_whitespace().nth(0).unwrap();
        let is_special_instruction = line.contains(" X ");
        if is_special_instruction {
            println!("SPECIAL LINE: {line:?}");
        }
        if line.contains(" at ") {
            let coord_pair = line
                .split_whitespace()
                .nth(3)
                .unwrap()
                .split(',')
                .map(|num| num.parse::<isize>().unwrap())
                .collect::<Vec<isize>>();
            if is_special_instruction {
                special_instruction = Some(Operation {
                    p: label,
                    t: InfoType::At,
                    l1: None,
                    l2: None,
                    n1: Some(coord_pair[0]),
                    n2: Some(coord_pair[1]),
                });
                return;
            }

            let mut existing_list: Vec<Operation<'_>> = match node_map.get(&label) {
                Some(list) => list.clone(),
                None => vec![],
            };
            existing_list.push(Operation {
                p: label,
                t: InfoType::At,
                l1: None,
                l2: None,
                n1: Some(coord_pair[0]),
                n2: Some(coord_pair[1]),
            });
            node_map.insert(label, existing_list);
        } else if line.contains(" from ") {
            let from_label = line.split_whitespace().nth(4).unwrap();
            let displacement = line
                .split_whitespace()
                .nth(2)
                .unwrap()
                .split(',')
                .map(|num| num.parse::<isize>().unwrap())
                .collect::<Vec<isize>>();
            if is_special_instruction {
                special_instruction = Some(Operation {
                    p: label,
                    t: InfoType::From,
                    l1: Some(from_label),
                    l2: None,
                    n1: Some(displacement[0]),
                    n2: Some(displacement[1]),
                });
                return;
            }
            let mut existing_list: Vec<Operation<'_>> = match node_map.get(&label) {
                Some(list) => list.clone(),
                None => vec![],
            };
            existing_list.push(Operation {
                p: label,
                t: InfoType::From,
                l1: Some(from_label),
                l2: None,
                n1: Some(displacement[0]),
                n2: Some(displacement[1]),
            });
            node_map.insert(label, existing_list);
        } else if line.contains(" between ") {
            let label_a = line.split_whitespace().nth(3).unwrap();
            let label_b = line.split_whitespace().nth(5).unwrap();
            if is_special_instruction {
                special_instruction = Some(Operation {
                    p: label,
                    t: InfoType::Between,
                    l1: Some(label_a),
                    l2: Some(label_b),
                    n1: None,
                    n2: None,
                });
                return;
            }
            let mut existing_list: Vec<Operation<'_>> = match node_map.get(&label) {
                Some(list) => list.clone(),
                None => vec![],
            };
            existing_list.push(Operation {
                p: label,
                t: InfoType::Between,
                l1: Some(label_a),
                l2: Some(label_b),
                n1: None,
                n2: None,
            });
            node_map.insert(label, existing_list);
        } else {
            panic!("Not one of the three operations")
        }
    });
    println!("Found special Instruction: {:?}", special_instruction);

    let special_node_regular_instruction = node_map
        .get(&special_instruction.unwrap().p)
        .unwrap()
        .clone();

    println!(
        "Len: {}, {:?}",
        special_node_regular_instruction.len(),
        special_node_regular_instruction
    );

    println!(
        "{:?}",
        node_map
            .iter()
            .filter(|(_label, list)| list.len() > 1)
            .map(|(_label, list)| list.len())
            .collect::<Vec<usize>>()
    );

    let special_node_location =
        handle_operation_part_2(&special_node_regular_instruction, &node_map);

    let special_instruction_to_decode = special_instruction.unwrap();
    let x_location = handle_inverted_operation(
        &special_instruction_to_decode,
        &special_node_location,
        &"X",
        &node_map,
    );
    println!("{},{}", x_location.0, x_location.1)
}

fn part2(data: &str) {
    let mut node_map: HashMap<&str, Vec<Operation>> = HashMap::new();
    // there are actually multiple instructions for some of the nodes
    data.lines().for_each(|line| {
        let label = line.split_whitespace().nth(0).unwrap();
        if line.contains(" at ") {
            let coord_pair = line
                .split_whitespace()
                .nth(3)
                .unwrap()
                .split(',')
                .map(|num| num.parse::<isize>().unwrap())
                .collect::<Vec<isize>>();

            let mut existing_list: Vec<Operation<'_>> = match node_map.get(&label) {
                Some(list) => list.clone(),
                None => vec![],
            };
            existing_list.push(Operation {
                p: label,
                t: InfoType::At,
                l1: None,
                l2: None,
                n1: Some(coord_pair[0]),
                n2: Some(coord_pair[1]),
            });
            node_map.insert(label, existing_list);
        } else if line.contains(" from ") {
            let from_label = line.split_whitespace().nth(4).unwrap();
            let displacement = line
                .split_whitespace()
                .nth(2)
                .unwrap()
                .split(',')
                .map(|num| num.parse::<isize>().unwrap())
                .collect::<Vec<isize>>();

            let mut existing_list: Vec<Operation<'_>> = match node_map.get(&label) {
                Some(list) => list.clone(),
                None => vec![],
            };
            existing_list.push(Operation {
                p: label,
                t: InfoType::From,
                l1: Some(from_label),
                l2: None,
                n1: Some(displacement[0]),
                n2: Some(displacement[1]),
            });
            node_map.insert(label, existing_list);
        } else if line.contains(" between ") {
            let label_a = line.split_whitespace().nth(3).unwrap();
            let label_b = line.split_whitespace().nth(5).unwrap();

            let mut existing_list: Vec<Operation<'_>> = match node_map.get(&label) {
                Some(list) => list.clone(),
                None => vec![],
            };
            existing_list.push(Operation {
                p: label,
                t: InfoType::Between,
                l1: Some(label_a),
                l2: Some(label_b),
                n1: None,
                n2: None,
            });
            node_map.insert(label, existing_list);
        } else {
            panic!("Not one of the three operations")
        }
    });

    // one of the nodes with multiple instructions is special it has the information required to find X

    let special_instruction = node_map
        .iter()
        .flat_map(|(label, operations)| operations.iter().map(move |op| (label, op)))
        .find(|(_label, op)| op.l1 == Some(&"X") || op.l2 == Some(&"X"))
        .unwrap();

    println!("{special_instruction:?}");

    let mut info_to_check: Vec<(Operation, Vec<Operation>, Vec<Option<&str>>)> = vec![];

    let mut node_to_position_map: HashMap<&str, (usize, usize)> = HashMap::new();

    while !info_to_check.is_empty() {
        let (curr_operation, operation_pathway, is_indirect_target) = info_to_check.pop().unwrap();
    }
}
