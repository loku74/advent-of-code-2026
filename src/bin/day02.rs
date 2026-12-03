use std::{cmp::Reverse, fs};

const WAYPOINTS: &str = "roygbv";
const WAYPOINTS_LENGTH: usize = WAYPOINTS.len();

trait Waypoint {
    fn index(&self) -> usize;
    fn distance_to(&self, to: Self) -> usize;
}

impl Waypoint for char {
    fn index(&self) -> usize {
        WAYPOINTS
            .find(*self)
            .unwrap_or_else(|| panic!("unknown waypoint: {self}"))
    }

    fn distance_to(&self, to: Self) -> usize {
        (to.index() + WAYPOINTS_LENGTH - self.index() - 1) % WAYPOINTS_LENGTH + 1
    }
}

fn get_travel_distance(start: char, input: impl IntoIterator<Item = char>) -> usize {
    input
        .into_iter()
        .fold((start, 0), |(previous, acc), current| {
            (current, acc + previous.distance_to(current))
        })
        .1
}

fn get_rearranged_travel_distance(start: char, input: impl IntoIterator<Item = char>) -> usize {
    let mut chars: Vec<_> = input.into_iter().collect();
    chars.sort_by_key(|&c| Reverse(start.distance_to(c)));
    get_travel_distance(start, chars)
}

fn main() {
    let input = fs::read_to_string("./inputs/day02.txt").unwrap();

    let result_p1 = get_travel_distance('r', input.chars());
    let result_p2 = get_rearranged_travel_distance('r', input.chars());

    println!("Part 1: {result_p1}");
    println!("Part 2: {result_p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_soluces() {
        assert_eq!(get_travel_distance('r', "roygbv".chars()), 11);
        assert_eq!(get_travel_distance('r', "vbgyor".chars()), 30);
        assert_eq!(get_travel_distance('r', "vvvvvv".chars()), 35);
    }

    #[test]
    fn p2_soluces() {
        assert_eq!(get_rearranged_travel_distance('r', "vrvbvg".chars()), 33);
        assert_eq!(
            get_rearranged_travel_distance('r', "groovyyoyo".chars()),
            55
        );
        assert_eq!(
            get_rearranged_travel_distance('r', "roygbvroygbvroygbv".chars()),
            103
        );
    }

    #[test]
    fn jumping_to_itself_is_a_full_cycle() {
        for w in WAYPOINTS.chars() {
            assert_eq!(w.distance_to(w), WAYPOINTS_LENGTH, "from {w} to itself");
        }
    }

    #[test]
    fn next_waypoint_is_one_step() {
        let next_waypoints = WAYPOINTS.chars().cycle().skip(1);
        for (from, to) in WAYPOINTS.chars().zip(next_waypoints) {
            assert_eq!(from.distance_to(to), 1, "from {from} to {to}");
        }
    }

    #[test]
    fn there_and_back_is_a_full_cycle() {
        for a in WAYPOINTS.chars() {
            for b in WAYPOINTS.chars() {
                if a != b {
                    let round_trip = a.distance_to(b) + b.distance_to(a);
                    assert_eq!(round_trip, WAYPOINTS_LENGTH, "{a} -> {b} -> {a}");
                }
            }
        }
    }

    #[test]
    #[should_panic = "unknown waypoint: k"]
    fn rejects_unknown_waypoint() {
        'k'.index();
    }
}
