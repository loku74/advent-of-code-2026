use std::{collections::HashMap, fs};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Point(isize, isize);

impl Point {
    fn parse(s: &str) -> Option<Self> {
        let (x, y) = s.split_once(',')?;
        Some(Self(x.parse().ok()?, y.parse().ok()?))
    }

    fn distance(&self, rhs: Self) -> Self {
        Point(self.0 + rhs.0, self.1 + rhs.1)
    }

    fn between(lhs: Self, rhs: Self) -> Self {
        Point((lhs.0 + rhs.0) / 2, (lhs.1 + rhs.1) / 2)
    }
}

#[derive(Debug, PartialEq)]
enum Instruction {
    Position(Point),
    Distance(Point, String),
    Between(String, String),
}

fn parse_instructions(instructions: String) -> HashMap<String, Instruction> {
    let mut map = HashMap::new();

    for line in instructions.lines() {
        if let Some((location, instruction)) = line.split_once(" is ") {
            let location = String::from(location.trim());
            let instruction = String::from(instruction.trim());

            if let Some(rest) = instruction.strip_prefix("at ") {
                let point = Point::parse(rest).expect("invalid point");
                map.insert(location, Instruction::Position(point));
            } else if let Some(rest) = instruction.strip_prefix("between ") {
                let (pos_a, pos_b) = rest.split_once(" and ").unwrap();
                map.insert(
                    location,
                    Instruction::Between(pos_a.to_string(), pos_b.to_string()),
                );
            } else {
                let (coord, from) = instruction.split_once(" from ").unwrap();
                let offset = Point::parse(coord).expect("invalid offset");
                map.insert(location, Instruction::Distance(offset, from.to_string()));
            }
        }
    }

    map
}

fn get_coordinate(key: &str, map: &HashMap<String, Instruction>) -> Point {
    let instruction = map.get(key).unwrap();
    match instruction {
        Instruction::Position(p) => *p,
        Instruction::Distance(p, from) => {
            let result = get_coordinate(from, map);
            p.distance(result)
        }
        Instruction::Between(a, b) => {
            let p_a = get_coordinate(a, map);
            let p_b = get_coordinate(b, map);
            Point::between(p_a, p_b)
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
            ("A".to_string(), Instruction::Position(Point(10606, 13707))),
            (
                "B".to_string(),
                Instruction::Distance(Point(17, -161), "A".to_string()),
            ),
            (
                "C".to_string(),
                Instruction::Distance(Point(-91, 60), "D".to_string()),
            ),
            ("E".to_string(), Instruction::Position(Point(10379, 13888))),
            (
                "G".to_string(),
                Instruction::Distance(Point(0, 0), "H".to_string()),
            ),
            (
                "SHOVEL".to_string(),
                Instruction::Between("F".to_string(), "C".to_string()),
            ),
            ("F".to_string(), Instruction::Position(Point(9960, 13817))),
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

        assert_eq!(Point(10185, 13797), get_coordinate("SHOVEL", &map));
    }
}
