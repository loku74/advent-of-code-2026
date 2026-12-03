use std::fs;

const TREE: char = '#';

fn count_squares_from(row: &[char], (y, x): (usize, usize), map: &[Vec<char>]) -> usize {
    row[x..]
        .iter()
        .enumerate()
        .skip(1)
        .filter(|&(square_size, &cell)| {
            cell == TREE
                && map.get(y + square_size).is_some_and(|second_row| {
                    Some(&TREE) == second_row.get(x + square_size)
                        && Some(&TREE) == second_row.get(x)
                })
        })
        .count()
}

fn get_squares_count(map: &[Vec<char>]) -> usize {
    map.iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &cell)| cell == TREE)
                .map(move |(x, _)| count_squares_from(row, (y, x), map))
        })
        .sum()
}

fn parse_map(map: &str) -> Vec<Vec<char>> {
    map.lines().map(|line| line.chars().collect()).collect()
}

fn main() {
    let input = fs::read_to_string("./inputs/day03.txt").unwrap();

    let map = parse_map(&input);

    let result = get_squares_count(&map);
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soluces() {
        assert_eq!(
            get_squares_count(&parse_map("#.###\n.##.#\n##.##\n.#.#.\n.##.#")),
            1
        );
        assert_eq!(
            get_squares_count(&parse_map("#...#\n.....\n..#.#\n.....\n#.#.#")),
            2
        );
        assert_eq!(
            get_squares_count(&parse_map("#.#.#\n.....\n#.#.#\n.....\n#.#.#")),
            5
        );
        assert_eq!(
            get_squares_count(&parse_map("#####\n#####\n#####\n#####\n#####")),
            30
        );
    }
}
