use std::collections::{BTreeSet, HashSet};

use lib::coordinate::Coordinate;
use utils;

struct TreeMap {
    pub map: HashSet<Coordinate<u32>>,
    pub height: usize,
    pub width: usize,
}

impl TreeMap {
    pub fn new(input: &String) -> Self {
        let mut tree_map = HashSet::new();
        input.trim().lines().enumerate().for_each(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| c == &'#')
                .for_each(|(column, _)| {
                    tree_map
                        .insert(Coordinate {
                            x: column as u32,
                            y: row as u32,
                        })
                        .ok_or("Failed to insert tree")
                        .unwrap()
                })
        });

        Self {
            map: tree_map,
            height: input.lines().count(),
            width: input.lines().next().unwrap().chars().count(),
        }
    }

    pub fn within(&self, coordinate: &Coordinate<i32>) -> bool {
        (0..self.width as i32).contains(&coordinate.x)
            && (0..self.height as i32).contains(&coordinate.y)
    }

    pub fn diagonals(&self, origin: &Coordinate<u32>) -> Vec<Coordinate<u32>> {
        let mut diagonals = Vec::<_>::new();

        const DIAGONAL_DIRECTIONS: [Coordinate<i32>; 4] = [
            Coordinate::new(1, 1),
            Coordinate::new(1, -1),
            Coordinate::new(-1, -1),
            Coordinate::new(-1, 1),
        ];

        for direction in DIAGONAL_DIRECTIONS {
            let mut candidate: Coordinate<i32> = Into::<Coordinate<i32>>::into(origin) + direction;
            while self.within(&candidate) {
                if self.map.contains(&candidate.try_into().unwrap()) {
                    diagonals.push(candidate.try_into().unwrap());
                }
                candidate = candidate + direction;
            }
        }

        diagonals
    }
}

pub fn missing_corners(
    origin: &Coordinate<u32>,
    diagonal: &Coordinate<u32>,
) -> (Coordinate<u32>, Coordinate<u32>) {
    (
        Coordinate::new(origin.x, diagonal.y),
        Coordinate::new(diagonal.x, origin.y),
    )
}

fn part_one(input: &String) -> usize {
    let tree_map = TreeMap::new(input);

    let squares: HashSet<_> = tree_map
        .map
        .iter()
        .filter_map(|origin| {
            let diagonals = tree_map.diagonals(origin);
            if diagonals.len() > 0 {
                Some((origin, diagonals))
            } else {
                None
            }
        })
        .flat_map(|(origin, diagonals)| {
            diagonals
                .into_iter()
                .map(|diagonal| (origin, diagonal))
                .collect::<Vec<_>>()
        })
        .inspect(|f| println!("{:?}", f))
        .filter_map(|(origin, diagonal)| {
            let missing_corners = missing_corners(&origin, &diagonal);
            if tree_map.map.contains(&missing_corners.0.into())
                && tree_map.map.contains(&missing_corners.1.into())
            {
                let mut corners = BTreeSet::<Coordinate<u32>>::new();
                corners.insert(*origin);
                corners.insert(diagonal);
                corners.insert(missing_corners.0);
                corners.insert(missing_corners.1);
                Some(corners)
            } else {
                None
            }
        })
        .collect();

    println!("{:?}", squares);

    squares.len()
}

fn part_two(_input: &String) -> u32 {
    unimplemented!()
}

fn main() {
    let mut aoc = utils::AdventOfCode::new(2026, 3);
    let input = aoc
        .get_input()
        .expect("Failed to get an input for the problem");

    #[cfg(feature = "part1")]
    {
        let first_result = part_one(&input);
        println!("Part one result: {first_result}");
    }

    #[cfg(feature = "part2")]
    {
        let second_result = part_two(&input);
        println!("Part two result: {second_result}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUTS_COUNT: usize = 10;
    const INPUTS: [&str; INPUTS_COUNT] = [
        "#...#
.....
.....
.....
#...#",
        ".#..#
.....
.....
.#..#
.....",
        ".....
.....
.##..
.##..
.....",
        "#.###
.##.#
##.##
.#.#.
.##.#",
        "#..#
.##.
.##.
#..#",
        "#...#
.....
..#.#
.....
#.#.#",
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        ".##..
.##.#
.....
#.##.
..##.",
        "#.#.#
.....
#.#.#
.....
#.#.#",
        "#####
#####
#####
#####
#####",
    ];
    const RESULTS_ONE: [usize; INPUTS_COUNT] = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
    const RESULT_TWO: u32 = 0;

    #[test]
    #[cfg(feature = "part1")]
    fn part_one_test() {
        INPUTS
            .iter()
            .zip(RESULTS_ONE.iter())
            .for_each(|(&input, &result)| {
                let guess = part_one(&input.to_string());
                println!("Guess: {}\n{}", guess, input);
                assert_eq!(part_one(&input.to_string()), result)
            });
    }

    #[test]
    #[cfg(feature = "part2")]
    fn part_two_test() {
        assert_eq!(part_two(&INPUT.to_string()), RESULT_TWO);
    }

    #[test]
    fn tree_map_test() {
        const TREE_MAP_RESULTS: [usize; INPUTS_COUNT] = [4, 4, 4, 16, 8, 7, 8, 10, 9, 25];
        INPUTS
            .iter()
            .zip(TREE_MAP_RESULTS.iter())
            .for_each(|(&input, &result)| {
                assert_eq!(TreeMap::new(&input.to_string()).map.len(), result)
            });
    }

    #[test]
    fn diagonals_test() {
        const POINTS_COUNT: usize = 10;
        const STARTING_POINTS: [Coordinate<u32>; POINTS_COUNT] = [
            Coordinate::new(0, 0),
            Coordinate::new(4, 0),
            Coordinate::new(0, 4),
            Coordinate::new(4, 4),
            Coordinate::new(2, 0),
            Coordinate::new(2, 4),
            Coordinate::new(0, 2),
            Coordinate::new(4, 2),
            Coordinate::new(2, 2),
            Coordinate::new(1, 1),
        ];
        const DIAGONALS_RESULTS: [usize; POINTS_COUNT] = [1, 1, 1, 1, 0, 0, 0, 0, 4, 2];

        let map = TreeMap::new(&INPUTS.first().unwrap().to_string());
        assert_eq!(
            map.diagonals(STARTING_POINTS.first().unwrap()),
            vec![Coordinate::new(4, 4)]
        );

        DIAGONALS_RESULTS
            .iter()
            .zip(STARTING_POINTS.iter())
            .for_each(|(result, point)| {
                assert_eq!(&map.diagonals(point).len(), result, "Point: {:?}", point)
            });
    }
}
