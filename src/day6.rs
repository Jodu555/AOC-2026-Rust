use std::{
    assert_eq,
    collections::{HashMap, VecDeque},
    fs::read_to_string,
    hash::Hash,
};

pub fn run() {
    let input = read_to_string("input.txt").unwrap();

    assert_eq!(
        part1(
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
        ),
        6
    );

    //Part 1
    println!("Part 1: {}", part1(&input));

    //Part 2
    // println!("Part 2: {}", part2(&input));
}

type Graph = HashMap<u32, Vec<u32>>;

fn part1(input: &str) -> u32 {
    let graph = build_graph(&input);
    // dbg!(&graph);

    let mut best_node = 0;
    let mut best_distance = u32::MAX;

    for &node in graph.keys() {
        let distances = bfs(&graph, node);

        let max_distance = distances.values().max().copied().unwrap_or(0);

        if max_distance < best_distance {
            best_distance = max_distance;
            best_node = node;
        }
    }

    best_node
}

fn bfs(graph: &Graph, start: u32) -> HashMap<u32, u32> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let current_distance = distances[&current];
        if let Some(neighbors) = graph.get(&current) {
            for &neighbor in neighbors {
                if !distances.contains_key(&neighbor) {
                    distances.insert(neighbor, current_distance + 1);
                    queue.push_back(neighbor);
                }
            }
        }
    }

    distances
}

fn build_graph(input: &str) -> Graph {
    let mut graph = Graph::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (node, neighbors) = line.split_once('-').unwrap();
        let node: u32 = node.trim().parse().unwrap();

        for neighbor in neighbors.split(',') {
            let neighbor: u32 = neighbor.trim().parse().unwrap();

            graph.entry(node).or_default().push(neighbor);
            graph.entry(neighbor).or_default().push(node);
        }
    }

    graph
}
