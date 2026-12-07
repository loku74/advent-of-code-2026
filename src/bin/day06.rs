use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

use itertools::Itertools;

type Graph<'a> = HashMap<&'a str, HashSet<&'a str>>;

fn distance_from<'a>(graph: &'a Graph, start: &'a str) -> HashMap<&'a str, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(current) = queue.pop_front() {
        let next_distance = distances[current] + 1;

        for &neighbor in &graph[current] {
            if !distances.contains_key(neighbor) {
                distances.insert(neighbor, next_distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn graph_corners<'a>(graph: &'a Graph) -> HashSet<&'a str> {
    graph
        .iter()
        .filter(|&(_, set)| set.len() == 2)
        .map(|(&corner, _)| corner)
        .collect()
}

fn parse_graph<'a>(input: &'a str) -> Graph<'a> {
    let mut graph: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line in input.lines() {
        if let Some((light, connections)) = line.split_once('-') {
            for connection in connections.split(',') {
                graph.entry(light).or_default().insert(connection);
                graph.entry(connection).or_default().insert(light);
            }
        }
    }

    graph
}

fn solve_p1(graph: &Graph) -> usize {
    let corners = graph_corners(graph);
    let distances = corners
        .iter()
        .map(|&corner| distance_from(graph, corner))
        .collect::<Vec<_>>();

    distances[0]
        .keys()
        .find(|&&light| distances.iter().map(|d| d[light]).all_equal())
        .expect("a square grid with an odd side should have a middle light")
        .parse()
        .expect("light ids should be numbers")
}

fn main() {
    let input = fs::read_to_string("./inputs/day06.txt").unwrap();

    let graph = parse_graph(&input);

    let result_p1 = solve_p1(&graph);

    println!("Part 1: {result_p1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn test_parse_graph() {
        let expected = HashMap::from([
            ("1", HashSet::from(["3", "4", "6"])),
            ("2", HashSet::from(["5", "9"])),
            ("3", HashSet::from(["1", "8"])),
            ("4", HashSet::from(["1", "9"])),
            ("5", HashSet::from(["2", "6", "7"])),
            ("6", HashSet::from(["1", "5", "8", "9"])),
            ("7", HashSet::from(["5", "8"])),
            ("8", HashSet::from(["3", "6", "7"])),
            ("9", HashSet::from(["2", "4", "6"])),
        ]);

        assert_eq!(parse_graph(EXAMPLE), expected);
    }

    #[test]
    fn test_graph_corners() {
        assert_eq!(
            HashSet::from(["2", "3", "4", "7"]),
            graph_corners(&parse_graph(EXAMPLE))
        );
    }

    #[test]
    fn test_distance_from() {
        // 4--9--2
        // |  |  |
        // 1--6--5
        // |  |  |
        // 3--8--7
        let graph = parse_graph(EXAMPLE);

        // from a corner
        assert_eq!(
            distance_from(&graph, "2"),
            HashMap::from([
                ("2", 0),
                ("9", 1),
                ("5", 1),
                ("4", 2),
                ("6", 2),
                ("7", 2),
                ("1", 3),
                ("8", 3),
                ("3", 4),
            ])
        );

        // from an edge
        assert_eq!(
            distance_from(&graph, "5"),
            HashMap::from([
                ("5", 0),
                ("2", 1),
                ("6", 1),
                ("7", 1),
                ("9", 2),
                ("1", 2),
                ("8", 2),
                ("4", 3),
                ("3", 3),
            ])
        );

        // from the middle
        assert_eq!(
            distance_from(&graph, "6"),
            HashMap::from([
                ("6", 0),
                ("9", 1),
                ("1", 1),
                ("5", 1),
                ("8", 1),
                ("4", 2),
                ("2", 2),
                ("3", 2),
                ("7", 2),
            ])
        );
    }

    #[test]
    fn soluces_p1() {
        let graph = parse_graph(EXAMPLE);

        assert_eq!(solve_p1(&graph), 6);
    }
}
