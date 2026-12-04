use std::collections::HashMap;

mod day01;
mod day02;
mod day03;
mod day04;
mod day_setup;

const DAY: u32 = 4;
fn main() {
    let mut puzzles: HashMap<u32, fn()> = HashMap::new();
    puzzles.insert(1, day01::run);
    puzzles.insert(2, day02::run);
    puzzles.insert(3, day03::run);
    puzzles.insert(4, day04::run);

    puzzles.get(&DAY).expect("Day not implemented yet")();
}
