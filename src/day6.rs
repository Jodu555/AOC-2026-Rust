use std::{
    assert_eq,
    collections::{HashMap, VecDeque},
    fs::read_to_string,
    panic,
};

pub fn run(silence: bool) {
    let input = read_to_string("input-day6.txt").unwrap();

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
    let res_part1 = part1(&input);
    if !silence {
        println!("Part 1: {}", res_part1);
    }

    //Part 2
    let res_part2 = part2(&input);
    if !silence {
        println!("Part 2: {:?}", res_part2);
    }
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

fn part2(input: &str) -> (i64, i64) {
    let graph = build_graph(&input);

    let corners: Vec<u32> = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
        .collect();

    assert_eq!(
        corners.len(),
        4,
        "We Expect a grid to have 4 corners.... Dont we ?"
    );

    let origin = corners[0];

    let origin_distances = bfs(&graph, origin);

    // Find the opposite corner. Which should given a square grid be the furthest corner
    let opposite = *corners
        .iter()
        .filter(|&&node| node != origin)
        .max_by_key(|&&node| origin_distances[&node])
        .unwrap();

    // Opposite corners are 2*N nodes apart
    let side_length = origin_distances[&opposite] / 2;

    //Pick one of the adjacent corners as X whatever coner comes first
    let x_corner = *corners
        .iter()
        .find(|&&node| node != origin && node != opposite)
        .unwrap();

    let x_distance = bfs(&graph, x_corner);

    let mut coordinates: HashMap<u32, (i64, i64)> = HashMap::new();

    for &node in graph.keys() {
        let d1 = origin_distances[&node] as i64;
        let d2 = x_distance[&node] as i64;

        let n = side_length as i64;

        let x = (d1 - d2 + n) / 2;
        let y = d1 - x;

        coordinates.insert(node, (x, y).to_owned());
    }

    // Known coordinates from the puzzle
    let known = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    // All eight possible rotations / mirrorings of a square thank you AI for just giving me this
    let transforms = [
        (1, 0, 0, 1),
        (1, 0, 0, -1),
        (-1, 0, 0, 1),
        (-1, 0, 0, -1),
        (0, 1, 1, 0),
        (0, 1, -1, 0),
        (0, -1, 1, 0),
        (0, -1, -1, 0),
    ];

    let (x1, y1) = coordinates[&1];

    for (a, b, c, d) in transforms {
        // Translation needed to put light 1 at (47, 30)
        let tx = 47 - (a * x1 + b * y1);
        let ty = 30 - (c * x1 + d * y1);

        let matches = known.iter().all(|&(node, (expected_x, expected_y))| {
            let (x, y) = coordinates[&node];
            let actual_x = a * x + b * y + tx;
            let actual_y = c * x + d * y + ty;
            actual_x == expected_x && actual_y == expected_y
        });
        if matches {
            let (x, y) = coordinates[&2026];

            return (a * x + b * y + tx, c * x + d * y + ty);
        }
    }

    panic!("How the f");
}
