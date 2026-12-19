use std::{cmp::Reverse, collections::BTreeMap};

use utils;

fn get_input_counts(input: &String) -> Vec<(u32, u32)> {
    let mut input_counts = BTreeMap::<u32, u32>::new();

    input
        .lines()
        .map(|d| d.parse::<u32>().unwrap())
        .for_each(|id| {
            *input_counts.entry(id).or_insert(0) += 1;
        });

    let to_sort_counts: Vec<(u32, u32)> = input_counts.into_iter().map(|t| t).collect();
    return to_sort_counts;
}

fn part_one(input: &String) -> u32 {
    let mut sorted_counts = get_input_counts(input);
    sorted_counts.sort_by_key(|&(_, count)| Reverse(count));

    return sorted_counts[..3].iter().map(|(id, _)| *id).product();
}

fn part_two(input: &String) -> u32 {
    let mut sorted_counts = get_input_counts(input);
    sorted_counts.sort_by_key(|&(_, count)| count);

    return sorted_counts[..3].iter().map(|(id, _)| *id).product();
}

fn main() {
    let mut aoc = utils::AdventOfCode::new(2026, 1);
    let input = aoc
        .get_input()
        .expect("Failed to get an input for the problem");

    let first_result = part_one(&input);
    println!("Part one result: {first_result}");

    let second_result = part_two(&input);
    println!("Part two result: {second_result}");
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    const RESULT_ONE: u32 = 186276;
    const RESULT_TWO: u32 = 193050;

    #[test]
    fn part_one_test() {
        if RESULT_ONE != 0 {
            assert_eq!(part_one(&INPUT.to_string()), RESULT_ONE);
        }
    }

    #[test]
    fn part_two_test() {
        if RESULT_TWO != 0 {
            assert_eq!(part_two(&INPUT.to_string()), RESULT_TWO);
        }
    }
}
