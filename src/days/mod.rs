pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;

use crate::solution::Solution;

pub fn get_day(day: u8) -> Option<Box<dyn Solution>> {
    match day {
        1 => Some(Box::new(day01::Day01)),
        2 => Some(Box::new(day02::Day02)),
        3 => Some(Box::new(day03::Day03)),
        4 => Some(Box::new(day04::Day04)),
        _ => None,
    }
}
