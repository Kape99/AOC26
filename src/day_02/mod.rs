use std::collections::HashMap;

use crate::hello;

pub fn execute_base() {
    let contents: Vec<char> = hello::read_file("src/day_02/input.txt")
        .trim()
        .chars()
        .collect();
    let distance = compute_distance(&contents);
    println!("The distance is: {distance}");
    let distance = compute_long_distance(&contents);
    println!("The long distance is: {distance}")
}
fn compute_distance(commands: &[char]) -> i32 {
    let mut old_position = 0;
    let mut total = 0;

    commands.iter().for_each(|f| {
        if let Some(value) = position(*f) {
            let new_distance = (6 + value - old_position) % 6;
            if new_distance == 0 {
                total += 6;
            }
            total += new_distance;
            old_position = value;
        } else {
            println!("{f} not found")
        }
    });

    total
}

fn compute_long_distance(commands: &[char]) -> i32 {
    let mut sorted = commands.to_vec();
    sorted.sort_by_key(|color| {
        std::cmp::Reverse(match position(*color) {
            Some(0) => 6,
            Some(pos) => pos,
            None => i32::MIN,
        })
    });

    compute_distance(&sorted)
}

fn position(color: char) -> Option<i32> {
    match color {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_distance_1() {
        let input: Vec<char> = "rrbbyy".to_string().chars().collect();
        let result = compute_distance(&input);
        assert_eq!(result, 32);
    }
    #[test]
    fn counts_distance_2() {
        let input: Vec<char> = "rybryb".to_string().chars().collect();
        let long_result = compute_long_distance(&input);
        assert_eq!(long_result, 32);
    }
}
