use utils;
mod bounded_i32;
use bounded_i32::BoundedI32;

#[derive(Debug)]
pub struct SafeDial {
    pub position: u8,
    pub wraps: u32,
}

impl Default for SafeDial {
    fn default() -> Self {
        SafeDial {
            position: 50,
            wraps: 0,
        }
    }
}

impl SafeDial {
    const MAX_NUM: i32 = 99;

    pub fn new(position: i32, wraps: u32) -> Self {
        let leftover = position % Self::MAX_NUM;
        let leftover_wraps = (position.abs() / Self::MAX_NUM) as u32;
        if leftover < 0 {
            Self {
                position: (leftover + Self::MAX_NUM + 1) as u8,
                wraps: wraps + leftover_wraps + 1,
            }
        } else if leftover > Self::MAX_NUM {
            Self {
                position: (leftover - Self::MAX_NUM + 1) as u8,
                wraps: wraps + leftover_wraps + 1,
            }
        } else {
            Self {
                position: leftover as u8,
                wraps: wraps + leftover_wraps,
            }
        }
    }

    pub fn rotate(self: Self, rotations: i32) -> Self {
        let result = Self::new(self.position as i32 + rotations, self.wraps);
        println!("{self:?} {result:?}");
        result
    }
}

fn part_one(input: &String) -> u32 {
    let (zeroes, _dial) = input
        .lines()
        .map(|line| {
            let mut chars = line.chars();
            match chars.next() {
                Some('L') => -chars.collect::<String>().parse::<i32>().unwrap(),
                Some('R') => chars.collect::<String>().parse::<i32>().unwrap(),
                _ => panic!("IDK!"),
            }
        })
        .fold((0u32, BoundedI32::<0, 99>::new(50)), |mut acc, value| {
            // println!("Wheel: {} | Rot: {} | 0s: {}", acc.1.value, value, acc.0);
            acc.1 = acc.1 + value;
            if acc.1.value == 0 {
                acc.0 += 1;
            }

            acc
        });
    zeroes
}

// fn part_one(input: &String) -> u32 {
//     let (zeroes, _dial) = input
//         .lines()
//         .map(|line| {
//             let mut chars = line.chars();
//             match chars.next() {
//                 Some('L') => -chars.collect::<String>().parse::<i32>().unwrap(),
//                 Some('R') => chars.collect::<String>().parse::<i32>().unwrap(),
//                 _ => panic!("IDK!"),
//             }
//         })
//         .fold((0u32, SafeDial::default()), |mut acc, value| {
//             println!("Wheel: {} | Rot: {} | 0s: {}", acc.1.position, value, acc.0);
//             acc.1.rotate(value);
//             if acc.1.position == 0 {
//                 acc.0 += 1;
//             }

//             acc
//         });
//     zeroes
// }

fn part_two(input: &String) -> u32 {
    let dial = input
        .lines()
        .map(|line| {
            let mut chars = line.chars();
            match chars.next() {
                Some('L') => -chars.collect::<String>().parse::<i32>().unwrap(),
                Some('R') => chars.collect::<String>().parse::<i32>().unwrap(),
                _ => panic!("IDK!"),
            }
        })
        .fold(BoundedI32::<0, 99>::new(50), |mut acc, value| {
            // println!(
            //     "Wheel: {} | Rot: {} | 0 passes: {}",
            //     acc.value, value, acc.wraps
            // );
            acc = acc + value;

            acc
        });
    dial.wraps as u32
}

fn main() {
    let mut aoc = utils::AdventOfCode::new(2025, 1);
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
    const INPUT: &str = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
    const RESULT_ONE: u32 = 3;
    const RESULT_TWO: u32 = 6;

    #[test]
    fn part_one_test() {
        assert_eq!(part_one(&INPUT.to_string()), RESULT_ONE);
    }

    #[test]
    fn part_two_test() {
        assert_eq!(part_two(&INPUT.to_string()), RESULT_TWO);
    }

    #[test]
    fn rotate_simple() {
        let mut dial = SafeDial::default();

        dial = dial.rotate(10);
        assert_eq!(dial.position, 60);
        assert_eq!(dial.wraps, 0);

        dial = dial.rotate(-10);
        assert_eq!(dial.position, 50);
        assert_eq!(dial.wraps, 0);
    }

    // #[test]
    // fn rotate_past_zero() {
    //     let mut dial = SafeDial::default();

    //     dial = dial.rotate(-60);
    //     assert_eq!(dial.position, 90);
    //     assert_eq!(dial.wraps, 1);

    //     dial = dial.rotate(20);
    //     assert_eq!(dial.position, 10);
    //     assert_eq!(dial.wraps, 2);
    // }
}
