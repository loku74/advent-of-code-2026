use std::fs;

const WAYPOINTS_LENGTH: u32 = 6;

trait Waypoint {
    fn index(&self) -> u32;
    fn distance_to(&self, to: Self) -> u32;
}

impl Waypoint for char {
    fn index(&self) -> u32 {
        match *self {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => panic!("unknown waypoint: {self}"),
        }
    }

    fn distance_to(&self, to: Self) -> u32 {
        (to.index() + WAYPOINTS_LENGTH - self.index() - 1) % WAYPOINTS_LENGTH + 1
    }
}

fn get_travel_distance(start: char, input: &str) -> u32 {
    input
        .chars()
        .fold((start, 0), |(previous, acc), current| {
            (current, acc + previous.distance_to(current))
        })
        .1
}

fn main() {
    let input = fs::read_to_string("./inputs/day02.txt").unwrap();

    let result = get_travel_distance('r', &input);
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soluces() {
        assert_eq!(get_travel_distance('r', "roygbv"), 11);
        assert_eq!(get_travel_distance('r', "vbgyor"), 30);
        assert_eq!(get_travel_distance('r', "vvvvvv"), 35);
    }

    #[test]
    fn single_jumps_from_r() {
        assert_eq!(get_travel_distance('r', "r"), 6);
        assert_eq!(get_travel_distance('r', "o"), 1);
        assert_eq!(get_travel_distance('r', "y"), 2);
        assert_eq!(get_travel_distance('r', "g"), 3);
        assert_eq!(get_travel_distance('r', "b"), 4);
        assert_eq!(get_travel_distance('r', "v"), 5);
    }

    #[test]
    fn single_jumps_from_o() {
        assert_eq!(get_travel_distance('o', "r"), 5);
        assert_eq!(get_travel_distance('o', "o"), 6);
        assert_eq!(get_travel_distance('o', "y"), 1);
        assert_eq!(get_travel_distance('o', "g"), 2);
        assert_eq!(get_travel_distance('o', "b"), 3);
        assert_eq!(get_travel_distance('o', "v"), 4);
    }
}
