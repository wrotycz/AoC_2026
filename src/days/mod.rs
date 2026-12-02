pub mod day01;

use crate::solution::Solution;

pub fn get_day(day: u8) -> Option<Box<dyn Solution>> {
    match day {
        1 => Some(Box::new(day01::Day01)),
        _ => None,
    }
}
