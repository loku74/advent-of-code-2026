use std::{collections::HashMap, fs};

#[derive(Debug, PartialEq)]
enum Instruction {
    Position(isize, isize),
    Distance((isize, isize), String),
    Between(String, String),
}

fn parse_instructions(instructions: String) -> HashMap<String, Instruction> {
    let mut map = HashMap::new();

    for line in instructions.lines() {
        if let Some((location, instruction)) = line.split_once(" is ") {
            let location = String::from(location.trim());
            let instruction = String::from(instruction.trim());

            if instruction.starts_with("at") {
                let (x, y) = instruction
                    .strip_prefix("at ")
                    .unwrap()
                    .split_once(',')
                    .unwrap();
                map.insert(
                    location,
                    Instruction::Position(x.parse().unwrap(), y.parse().unwrap()),
                );
            } else if instruction.starts_with("between") {
                let (pos_a, pos_b) = instruction
                    .strip_prefix("between ")
                    .unwrap()
                    .split_once(" and ")
                    .unwrap();
                map.insert(
                    location,
                    Instruction::Between(pos_a.to_string(), pos_b.to_string()),
                );
            } else {
                let (coord, from) = instruction.split_once(" from ").unwrap();
                let (x, y) = coord.split_once(',').unwrap();
                map.insert(
                    location.to_string(),
                    Instruction::Distance(
                        (x.parse().unwrap(), y.parse().unwrap()),
                        from.to_string(),
                    ),
                );
            }
        }
    }

    map
}

fn get_coordinate(key: &str, map: &HashMap<String, Instruction>) -> (isize, isize) {
    let instruction = map.get(key).unwrap();
    match instruction {
        Instruction::Position(x, y) => (*x, *y),
        Instruction::Distance((x, y), from) => {
            let result = get_coordinate(from, map);
            (x + result.0, y + result.1)
        }
        Instruction::Between(a, b) => {
            let pos_a = get_coordinate(a, map);
            let pos_b = get_coordinate(b, map);
            ((pos_a.0 + pos_b.0) / 2, (pos_a.1 + pos_b.1) / 2)
        }
    }
}

fn main() {
    let input = fs::read_to_string("./inputs/day07.txt").unwrap();

    let map = parse_instructions(input);

    let result_p1 = get_coordinate("SHOVEL", &map);

    println!("Part 1: {result_p1:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
        A is at 10606,13707\n\
        B is +17,-161 from A\n\
        C is -91,+60 from D\n\
        E is at 10379,13888\n\
        G is +0,-0 from H\n\
        SHOVEL is between F and C\n\
        F is at 9960,13817\n\
        D is between E and B";

    #[test]
    fn test_parse_instructions() {
        let expected = HashMap::from([
            ("A".to_string(), Instruction::Position(10606, 13707)),
            (
                "B".to_string(),
                Instruction::Distance((17, -161), "A".to_string()),
            ),
            (
                "C".to_string(),
                Instruction::Distance((-91, 60), "D".to_string()),
            ),
            ("E".to_string(), Instruction::Position(10379, 13888)),
            (
                "G".to_string(),
                Instruction::Distance((0, 0), "H".to_string()),
            ),
            (
                "SHOVEL".to_string(),
                Instruction::Between("F".to_string(), "C".to_string()),
            ),
            ("F".to_string(), Instruction::Position(9960, 13817)),
            (
                "D".to_string(),
                Instruction::Between("E".to_string(), "B".to_string()),
            ),
        ]);

        assert_eq!(parse_instructions(EXAMPLE.to_string()), expected);
    }

    #[test]
    fn test_get_coordinate() {
        let map = parse_instructions(EXAMPLE.to_string());

        assert_eq!((10185, 13797), get_coordinate("SHOVEL", &map));
    }
}
