use std::{
    collections::{HashMap, HashSet},
    fs,
};

const UNKNOWN: char = '?';

fn has_no_clash(input: &str, k: usize) -> bool {
    let mut instruction_colors = HashMap::new();

    input
        .chars()
        .enumerate()
        .filter(|&(_, c)| c != UNKNOWN)
        .all(|(i, c)| {
            instruction_colors
                .insert(i % k, c)
                .is_none_or(|old| c == old)
        })
}

fn printer_instructions(input: &str) -> usize {
    let min_k = input
        .chars()
        .filter(|&c| c != UNKNOWN)
        .collect::<HashSet<_>>()
        .len()
        .max(1);

    (min_k..=input.len())
        .find(|&k| has_no_clash(input, k))
        .expect("a k equal to the barcode length should always fit")
}

fn main() {
    let input = fs::read_to_string("./inputs/day04.txt").unwrap();
    let all_barcodes = input.lines().collect::<String>();

    let result_p1 = input.lines().map(printer_instructions).sum::<usize>();
    let result_p2 = printer_instructions(&all_barcodes);

    println!("Part 1: {result_p1}");
    println!("Part 2: {result_p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_soluces() {
        assert_eq!(printer_instructions("rgbrgbrgbr"), 3);
        assert_eq!(printer_instructions("?rv"), 2);
        assert_eq!(printer_instructions("o??v???y"), 5);
        assert_eq!(printer_instructions("??bg?v??"), 4);
        assert_eq!(printer_instructions("??b?????"), 1);
        assert_eq!(printer_instructions("???????"), 1);
    }

    #[test]
    fn p2_soluces() {
        assert_eq!(
            printer_instructions(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }
}
