use std::{println, time::Instant};

pub mod day1;
pub mod day10;
pub mod day11;
pub mod day12;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;
pub mod day7_2;
pub mod day8;
pub mod day9;

fn main() {
    println!("---- AOC 2026 Rust ----\n");

    run_day("Day 1", day1::run);
    run_day("Day 2", day2::run);
    run_day("Day 3", day3::run);
    run_day("Day 4", day4::run);
    run_day("Day 5", day5::run);
    run_day("Day 6", day6::run);
    run_day("Day 7", day7::run);
    run_day("Day 7_2", day7_2::run);
    run_day("Day 8", day8::run);
    run_day("Day 9", day9::run);
    run_day("Day 10", day10::run);
    run_day("Day 11", day11::run);
    run_day("Day 12", day12::run);
}

fn run_day<F>(name: &str, run: F)
where
    F: FnOnce(bool),
{
    let for_readme = match std::env::var("FOR_README").as_deref() {
        Ok("1") => true,
        _ => false,
    };
    println!("--- {} ---", name);

    let start = Instant::now();
    run(for_readme);
    let elapsed = start.elapsed();

    println!("Completed in: {:.3?}", elapsed);
    if !for_readme {
        println!("");
    }
}
