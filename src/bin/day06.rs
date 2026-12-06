use std::{
    collections::{HashMap, HashSet},
    fs,
};

fn solve_p1() -> usize {
    todo!();
}

fn graph_corners<'a>(graph: &HashMap<&'a str, HashSet<&'a str>>) -> HashSet<&'a str> {
    graph
        .iter()
        .filter(|&(_, set)| set.len() == 2)
        .map(|(&corner, _)| corner)
        .collect()
}

fn parse_graph(input: &str) -> HashMap<&str, HashSet<&str>> {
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

fn main() {
    let input = fs::read_to_string("./inputs/day06.txt").unwrap();

    let graph = parse_graph(&input);
    let corners = graph_corners(&graph);

    println!("{graph:#?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn parses_connections_both_ways() {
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
        assert_eq!(
            HashSet::from(["2", "3", "4", "7"]),
            graph_corners(&expected)
        );
    }

    #[test]
    fn soluces_p1() {
        assert_eq!(solve_p1(), 6);
    }
}
