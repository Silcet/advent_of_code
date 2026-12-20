use std::{cmp::Ordering, collections::HashMap};

use utils;

const MAP_CHARS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn distance_lut(current: char, target: char) -> u32 {
    if !MAP_CHARS.contains(&target) {
        return 0;
    }

    let current_index = MAP_CHARS.iter().position(|&c| c == current).unwrap();
    let target_index = MAP_CHARS.iter().position(|&c| c == target).unwrap();

    return match current_index.cmp(&target_index) {
        Ordering::Equal => MAP_CHARS.len(),
        Ordering::Less => target_index - current_index,
        Ordering::Greater => MAP_CHARS.len() - current_index + target_index,
    } as u32;
}

fn next_best(instruction: char) -> Vec<char> {
    let position = MAP_CHARS.iter().position(|&c| c == instruction).unwrap();

    MAP_CHARS[position + 1..MAP_CHARS.len()]
        .iter()
        .cloned()
        .chain(MAP_CHARS[0..position].iter().cloned())
        .rev()
        .collect()
}

fn ordered_instructions_to_string(ordered_instructions: Vec<(char, u32)>) -> String {
    ordered_instructions
        .into_iter()
        .fold(String::new(), |mut string, (char, count)| {
            for _ in 0..count {
                string.push(char);
            }
            string
        })
}

fn part_one(input: &String) -> u32 {
    let mut current_position = 'r';
    return input
        .trim()
        .chars()
        .map(|target_position| {
            let distance = distance_lut(current_position, target_position);
            // println!("{} -> {}: {}", current_position, target_position, distance);
            current_position = target_position;
            distance
        })
        .sum();
}

fn part_two(input: &String) -> u32 {
    let mut instruction_count = HashMap::<char, u32>::with_capacity(MAP_CHARS.len());
    input
        .trim()
        .chars()
        .for_each(|c| *instruction_count.entry(c).or_insert(0) += 1);

    println!("{}:\n{:?}", input, instruction_count);

    let mut sorted_instructions = Vec::<(char, u32)>::with_capacity(instruction_count.len());

    if instruction_count.contains_key(&'r') {
        sorted_instructions.push(('r', instruction_count.remove(&'r').unwrap()));
    }

    while !instruction_count.is_empty() {
        let last_key = sorted_instructions.last().unwrap().0;
        for next_best in next_best(last_key) {
            if instruction_count.contains_key(&next_best) {
                sorted_instructions
                    .push((next_best, instruction_count.remove(&next_best).unwrap()));
                break;
            }
        }
    }

    println!("{:?}", sorted_instructions);

    let sorted_instructions_string = ordered_instructions_to_string(sorted_instructions);
    println!("{}", sorted_instructions_string);

    part_one(&sorted_instructions_string)
}

fn main() {
    let mut aoc = utils::AdventOfCode::new(2026, 2);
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
    const INPUTS_ONE: [&str; 4] = ["obbvb", "roygbv", "vbgyor", "vvvvvv"];
    const RESULTS_ONE: [u32; 4] = [16, 11, 30, 35];
    const INPUTS_TWO: [&str; 4] = ["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];
    const RESULTS_TWO: [u32; 4] = [32, 33, 55, 103];

    #[test]
    fn part_one_test() {
        INPUTS_ONE
            .iter()
            .zip(RESULTS_ONE.iter())
            .for_each(|(&input, &result)| assert_eq!(part_one(&input.to_string()), result));
    }

    #[test]
    fn part_two_test() {
        INPUTS_TWO
            .iter()
            .zip(RESULTS_TWO.iter())
            .for_each(|(&input, &result)| assert_eq!(part_two(&input.to_string()), result));
    }

    #[test]
    fn distance_lut_test() {
        assert_eq!(distance_lut('r', 'r'), 6);
        assert_eq!(distance_lut('r', 'o'), 1);
        assert_eq!(distance_lut('r', 'v'), 5);
        assert_eq!(distance_lut('v', 'r'), 1);
        assert_eq!(distance_lut('o', 'r'), 5);
        assert_eq!(distance_lut('o', ' '), 0);
    }
}
