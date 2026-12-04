use crate::utils::file_reader::{get_input};

mod day1;
mod day2;
mod day3;
mod utils;

fn main() {
    println!("Day 1: \n {}", day1::solve(get_input("inputs/day1.txt")));
    println!("Day 2: \n {}", day2::solve(get_input("inputs/day2.txt")));
    println!("Day 3: \n {}", day3::solve(get_input("inputs/day3.txt")));
}
