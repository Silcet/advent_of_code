use std::{
    collections::{BTreeSet, HashSet},
    fmt::Debug,
    hash::Hash,
};

use lib::coordinate::{Coordinate, CoordinateTypes};
use utils;
use utils::debug_println;

struct TreeMap<T: CoordinateTypes> {
    pub map: HashSet<Coordinate<T>>,
    pub height: usize,
    pub width: usize,
}

impl<
        T: CoordinateTypes
            + Eq
            + Hash
            + TryInto<i32>
            + Copy
            + TryFrom<usize>
            + TryFrom<u32>
            + TryFrom<i32>,
    > TreeMap<T>
where
    <T as TryFrom<usize>>::Error: Debug,
    <T as TryInto<i32>>::Error: Debug,
    <T as TryFrom<i32>>::Error: Debug,
{
    pub fn new(input: &String) -> Self {
        let mut tree_map = HashSet::new();
        input.trim().lines().enumerate().for_each(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| c == &'#')
                .for_each(|(column, _)| {
                    tree_map
                        .insert(Coordinate {
                            x: column.try_into().unwrap(),
                            y: row.try_into().unwrap(),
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
        (0..self.width as i32).contains(&coordinate.x.try_into().unwrap())
            && (0..self.height as i32).contains(&coordinate.y.try_into().unwrap())
    }

    pub fn diagonals(&self, origin: &Coordinate<T>) -> Vec<Coordinate<T>> {
        let mut diagonals = Vec::<_>::new();

        const DIAGONAL_DIRECTIONS: [Coordinate<i32>; 4] = [
            Coordinate::new(1, 1),
            Coordinate::new(1, -1),
            Coordinate::new(-1, -1),
            Coordinate::new(-1, 1),
        ];

        for direction in DIAGONAL_DIRECTIONS {
            let mut candidate: Coordinate<i32> = Coordinate::new(
                origin.x.try_into().unwrap() + direction.x,
                origin.y.try_into().unwrap() + direction.y,
            );
            while self.within(&candidate) {
                let mapped_candidate = Coordinate::new(
                    candidate.x.try_into().unwrap(),
                    candidate.y.try_into().unwrap(),
                );
                if self.map.contains(&mapped_candidate) {
                    diagonals.push(mapped_candidate);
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

pub enum Direction {
    CW,
    CCW,
}

pub fn rotate_vector(vector: &Coordinate<i32>, direction: &Direction) -> Coordinate<i32> {
    match direction {
        Direction::CW => Coordinate::new(-vector.y, vector.x),
        Direction::CCW => Coordinate::new(vector.y, -vector.x),
    }
}

pub fn find_points_direction(
    origin: &Coordinate<i32>,
    vector: &Coordinate<i32>,
    direction: &Direction,
) -> BTreeSet<Coordinate<i32>> {
    let mut points = BTreeSet::<Coordinate<i32>>::new();
    let first_point = *origin + *vector;
    let second_point = first_point + rotate_vector(vector, direction);
    let third_point = second_point + rotate_vector(&(second_point - first_point), direction);
    points.insert(origin.clone());
    points.insert(first_point);
    points.insert(second_point);
    points.insert(third_point);
    points
}

fn part_one(input: &String) -> usize {
    let tree_map = TreeMap::<u32>::new(input);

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

    debug_println!("{:?}", squares);

    squares.len()
}

fn part_two(input: &String) -> u32 {
    let tree_map = TreeMap::<i32>::new(input);
    println!("{}", input);

    let squares: HashSet<_> = tree_map
        .map
        .iter()
        .map(|origin| {
            tree_map
                .map
                .iter()
                .map(|tree| (origin.clone(), (*tree - *origin)))
                .flat_map(|(origin, vector)| {
                    vec![
                        find_points_direction(&origin, &vector, &Direction::CW),
                        find_points_direction(&origin, &vector, &Direction::CCW),
                    ]
                })
                .filter(|square| {
                    square.len() == 4 && square.iter().all(|point| tree_map.map.contains(point))
                })
                .collect::<Vec<BTreeSet<Coordinate<i32>>>>()
        })
        .flatten()
        .collect();
    squares.len() as u32
}

#[cfg(feature = "experiment")]
fn experiment() {
    const INPUTS_TWO: [&str; 8] = [
        "#...#
.....
.....
.....
#...#",
        ".#...
....#
.....
#....
...#.",
        "..#..
.....
#...#
.....
..#..",
        "....#..
.......
#......
.......
......#
.......
..#....",
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        "#.###
.##.#
##.##
.#.#.
.##.#",
        "#######
#######
#######
#######
#######
#######
#######",
    ];

    INPUTS_TWO
        .iter()
        .take(2)
        .inspect(|input| println!("{}", input))
        .map(|&input| TreeMap::new(&input.to_string()))
        .for_each(|map| {
            println!("Has {} trees", map.map.len());
            map.map.iter().for_each(|tree| {
                map.map.iter().for_each(|other_tree| {
                    println!(
                        "{:?} - {:?} = {:?}",
                        tree,
                        other_tree,
                        Into::<Coordinate<i32>>::into(tree) - (*other_tree).into()
                    )
                });
            })
        });
}

fn main() {
    #[cfg(not(feature = "experiment"))]
    {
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

    #[cfg(feature = "experiment")]
    experiment();
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUTS_ONE_COUNT: usize = 10;
    const INPUTS_ONE: [&str; INPUTS_ONE_COUNT] = [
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
    const RESULTS_ONE: [usize; INPUTS_ONE_COUNT] = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
    const INPUTS_TWO_COUNT: usize = 8;
    const INPUTS_TWO: [&str; INPUTS_TWO_COUNT] = [
        "#...#
.....
.....
.....
#...#",
        ".#...
....#
.....
#....
...#.",
        "..#..
.....
#...#
.....
..#..",
        "....#..
.......
#......
.......
......#
.......
..#....",
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        "#.###
.##.#
##.##
.#.#.
.##.#",
        "#######
#######
#######
#######
#######
#######
#######",
    ];
    const RESULTS_TWO: [u32; INPUTS_TWO_COUNT] = [1, 1, 1, 1, 6, 6, 5, 196];

    #[test]
    #[cfg(feature = "part1")]
    fn part_one_test() {
        INPUTS_ONE
            .iter()
            .zip(RESULTS_ONE.iter())
            .for_each(|(&input, &result)| {
                debug_println!("Guess: {}\n{}", part_one(&input.to_string()), input);
                assert_eq!(part_one(&input.to_string()), result)
            });
    }

    #[test]
    #[cfg(feature = "part2")]
    fn part_two_test() {
        INPUTS_TWO
            .iter()
            .zip(RESULTS_TWO.iter())
            .for_each(|(&input, &result)| {
                debug_println!("Guess: {}\n{}", part_two(&input.to_string()), input);
                assert_eq!(part_two(&input.to_string()), result)
            });
    }

    #[test]
    fn tree_map_test() {
        const TREE_MAP_RESULTS: [usize; INPUTS_ONE_COUNT] = [4, 4, 4, 16, 8, 7, 8, 10, 9, 25];
        INPUTS_ONE
            .iter()
            .zip(TREE_MAP_RESULTS.iter())
            .for_each(|(&input, &result)| {
                assert_eq!(TreeMap::<u32>::new(&input.to_string()).map.len(), result)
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

        let map = TreeMap::new(&INPUTS_ONE.first().unwrap().to_string());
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
