use crate::hello;

use std::collections::HashMap;

pub fn execute_base() {
    let contents = hello::read_file("src/day_01/input_1.txt");

    let ranked = rank_by_count(&contents);
    for (number, count) in rank_by_count(&contents) {
        println!("{number}: {count}");
    }

    let mut result = 1;
    for (key, _) in ranked.iter().take(3) {
        result *= key;
    }
    println!("\nThe result for part one is:\n{result}");

    let mut result = 1;
    for (key, _) in ranked.iter().rev().take(3) {
        result *= key;
    }

    println!("\nThe result for part 2 is:\n{result}");
}

/// Count how often each number appears, sorted by count (highest first).
fn rank_by_count(contents: &str) -> Vec<(i32, i32)> {
    let nums: Vec<i32> = contents
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect();

    let mut counts: HashMap<i32, i32> = HashMap::new();
    for n in &nums {
        *counts.entry(*n).or_insert(0) += 1;
    }

    let mut ranked: Vec<(i32, i32)> = counts.into_iter().collect();
    ranked.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_repeated_numbers() {
        // TODO: extend this placeholder with the real puzzle cases
        let ranked = rank_by_count("5\n3\n5\n5\n3");
        assert_eq!(ranked, vec![(5, 3), (3, 2)]);
    }

    #[test]
    fn empty_input_yields_nothing() {
        assert_eq!(rank_by_count(""), vec![]);
    }
}
