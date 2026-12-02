use std::collections::HashMap;

mod day01;
mod day02;
mod day_setup;

const DAY: u32 = 2;
fn main() {
    let mut puzzles: HashMap<u32, fn()> = HashMap::new();
    puzzles.insert(1, day01::run);
    puzzles.insert(2, day02::run);

    puzzles.get(&DAY).expect("Day not implemented yet")();
}
