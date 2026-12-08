use crate::utils::file_reader::{get_input};
use std::time::{SystemTime};

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod utils;

fn main() {
    let time_at_start = SystemTime::now();
    println!("Day 1: \n {}", day1::solve(get_input("inputs/day1.txt")));
    println!("Day 2: \n {}", day2::solve(get_input("inputs/day2.txt")));
    println!("Day 3: \n {}", day3::solve(get_input("inputs/day3.txt")));
    println!("Day 4: \n {}", day4::solve(get_input("inputs/day4.txt")));
    println!("Day 5: \n {}", day5::solve(get_input("inputs/day5.txt")));
    println!("Day 6: \n {}", day6::solve(get_input("inputs/day6.txt")));
    println!("Day 7: \n {}", day7::solve(get_input("inputs/day7.txt")));
    println!("Day 8: \n {}", day8::solve(get_input("inputs/day8.txt")));
    println!("Done in: {} milliseconds",SystemTime::now().duration_since(time_at_start).unwrap().as_millis());
}
