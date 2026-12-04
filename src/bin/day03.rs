use std::{
    collections::HashSet,
    fs,
    ops::{Add, Sub},
};

const TREE: char = '#';

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Point(isize, isize);

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl Point {
    const ZERO: Self = Self(0, 0);

    fn rotate90(self) -> Self {
        Self(-self.1, self.0)
    }
}

#[derive(Clone, Copy)]
enum Orientation {
    AxisAligned,
    AnyRotation,
}

impl Orientation {
    fn allows(self, side: Point) -> bool {
        match self {
            Self::AxisAligned => side.1 == 0,
            Self::AnyRotation => true,
        }
    }

    /// Each square is found once per side we can start from.
    fn times_found(self) -> usize {
        match self {
            Self::AxisAligned => 2,
            Self::AnyRotation => 4,
        }
    }
}

fn tree_positions(input: &str) -> HashSet<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, cell)| cell == TREE)
                .map(move |(x, _)| Point(y as isize, x as isize))
        })
        .collect()
}

fn count_squares(trees: &HashSet<Point>, orientation: Orientation) -> usize {
    let sides_found = trees
        .iter()
        .flat_map(|&a| trees.iter().map(move |&b| (a, b - a)))
        .filter(|&(_, u)| u != Point::ZERO && orientation.allows(u))
        .filter(|&(a, u)| {
            let v = u.rotate90();
            let c = a + v;
            let d = c + u;
            trees.contains(&c) && trees.contains(&d)
        })
        .count();

    sides_found / orientation.times_found()
}

fn main() {
    let input = fs::read_to_string("./inputs/day03.txt").unwrap();

    let trees = tree_positions(&input);

    let result_p1 = count_squares(&trees, Orientation::AxisAligned);
    let result_p2 = count_squares(&trees, Orientation::AnyRotation);

    println!("Part 1: {result_p1}");
    println!("Part 2: {result_p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_soluces() {
        assert_eq!(
            count_squares(
                &tree_positions("#.###\n.##.#\n##.##\n.#.#.\n.##.#"),
                Orientation::AxisAligned
            ),
            1
        );
        assert_eq!(
            count_squares(
                &tree_positions("#...#\n.....\n..#.#\n.....\n#.#.#"),
                Orientation::AxisAligned
            ),
            2
        );
        assert_eq!(
            count_squares(
                &tree_positions("#.#.#\n.....\n#.#.#\n.....\n#.#.#"),
                Orientation::AxisAligned
            ),
            5
        );
        assert_eq!(
            count_squares(
                &tree_positions("#####\n#####\n#####\n#####\n#####"),
                Orientation::AxisAligned
            ),
            30
        );
    }

    #[test]
    fn p2_soluces() {
        assert_eq!(
            count_squares(
                &tree_positions("#...#\n.....\n.....\n.....\n#...#"),
                Orientation::AnyRotation
            ),
            1
        );
        assert_eq!(
            count_squares(
                &tree_positions(".#...\n....#\n.....\n#....\n...#."),
                Orientation::AnyRotation
            ),
            1
        );
        assert_eq!(
            count_squares(
                &tree_positions("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
                Orientation::AnyRotation
            ),
            6
        );

        assert_eq!(
            count_squares(
                &tree_positions("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
                Orientation::AnyRotation
            ),
            6
        );

        assert_eq!(
            count_squares(
                &tree_positions("#.###\n.##.#\n##.##\n.#.#.\n.##.#"),
                Orientation::AnyRotation
            ),
            5
        );
        assert_eq!(
            count_squares(
                &tree_positions("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
                Orientation::AnyRotation
            ),
            196
        );
    }
}
