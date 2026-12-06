use std::collections::{HashMap, HashSet, VecDeque};

use crate::day_setup::{Part, read_file};

pub fn run() {
    // part 1
    let file_data = read_file(6, Part::SampleFirst);
    assert_eq!(solve(&file_data), 6);

    let file_data = read_file(6, Part::First);
    assert_eq!(solve(&file_data), 700);
}

#[derive(Debug)]
struct Edge {
    corner1: u32,
    corner2: u32,
    path: Vec<u32>,
}

impl Edge {
    fn adjacent_to(self: &Self, edge: &Edge) -> bool {
        let other_corners = vec![edge.corner1, edge.corner2];
        other_corners.contains(&self.corner1) || other_corners.contains(&self.corner2)
    }

    fn middle_node(self: &Self) -> u32 {
        self.path[self.path.len() / 2]
    }
}

fn solve(instructions: &Vec<String>) -> u32 {
    let wirings = parse_wirings(instructions);

    let corners = wirings
        .iter()
        .filter(|(_, target)| target.len() == 2)
        .map(|(source, _)| source)
        .collect::<Vec<_>>();
    assert_eq!(corners.len(), 4);

    let edges = find_edges(&wirings, &corners);
    let one_edge = &edges[0];
    let opposite_edge = opposite_edge(one_edge, &edges);
    let middle_path = shortest_path(
        one_edge.middle_node(),
        opposite_edge.middle_node(),
        &wirings,
    );
    let middle_node = middle_path[middle_path.len() / 2];

    println!("corners: {:?}", corners);
    println!("edges: {:?}", edges);
    println!("middle_node: {:?}", middle_node);

    return middle_node;
}

fn opposite_edge<'a>(edge: &Edge, edges: &'a [Edge]) -> &'a Edge {
    edges.iter().find(|e| !e.adjacent_to(edge)).unwrap()
}

fn find_edges(wirings: &HashMap<u32, HashSet<u32>>, corners: &Vec<&u32>) -> Vec<Edge> {
    let mut edges: Vec<Edge> = vec![];
    for &&corner1 in corners {
        for &&corner2 in corners {
            if corner1 < corner2 {
                let path = shortest_path(corner1, corner2, wirings);
                edges.push(Edge {
                    corner1,
                    corner2,
                    path,
                });
            }
        }
    }
    // all connections between corners, sort by length and get first for edge length
    edges.sort_by(|a, b| a.path.len().cmp(&b.path.len()));
    let edge_length = edges[0].path.len();
    edges.retain(|e| e.path.len() == edge_length);
    edges
}

fn shortest_path(from: u32, to: u32, wirings: &HashMap<u32, HashSet<u32>>) -> Vec<u32> {
    let mut queue = VecDeque::new();
    let mut distances = HashMap::new();
    let mut parents = HashMap::new();
    queue.insert(0, from);
    distances.insert(from, 0);

    while let Some(node) = queue.pop_front() {
        if node == to {
            break;
        }
        for neighbour in &wirings[&node] {
            if distances.get(neighbour).is_none() {
                distances.insert(*neighbour, distances[&node] + 1);
                parents.insert(neighbour, node);
                queue.push_back(*neighbour);
            }
        }
    }

    if distances.get(&to).is_none() {
        panic!("No path found between {} and {}", from, to);
    }

    let mut path = vec![to];
    let mut node = to;
    while node != from {
        node = parents[&node];
        path.push(node);
    }
    path.reverse();

    return path;
}

fn parse_wirings(instructions: &Vec<String>) -> HashMap<u32, HashSet<u32>> {
    let mut wirings: HashMap<u32, HashSet<u32>> = HashMap::new();
    for instruction in instructions {
        let lights = instruction.split("-").collect::<Vec<_>>();
        let light_from = lights[0].parse::<u32>().unwrap();
        let lights_to = lights[1]
            .split(",")
            .map(|s| s.parse::<u32>().unwrap())
            .collect::<Vec<_>>();
        for light_to in lights_to {
            wirings
                .entry(light_from)
                .or_insert(HashSet::new())
                .insert(light_to);
            wirings
                .entry(light_to)
                .or_insert(HashSet::new())
                .insert(light_from);
        }
    }
    return wirings;
}
