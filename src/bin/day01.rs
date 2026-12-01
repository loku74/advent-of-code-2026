use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("./inputs/day01.txt").unwrap();

    let mut counts: HashMap<i64, i32> = HashMap::new();
    for word in input.split_whitespace() {
        *counts.entry(word.parse().unwrap()).or_insert(0) += 1;
    }

    let mut entries: Vec<(i64, i32)> = counts.into_iter().collect();
    entries.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    let result_p1: i64 = entries.iter().take(3).map(|(id, _)| id).product();
    let result_p2: i64 = entries.iter().rev().take(3).map(|(id, _)| id).product();

    println!("Part 1: {result_p1}");
    println!("Part 2: {result_p2}");
}
