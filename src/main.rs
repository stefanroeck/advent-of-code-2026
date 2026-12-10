mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day08;
mod day09;
mod day_setup;

fn main() {
    let mut puzzles: Vec<fn()> = Vec::new();
    puzzles.push(day01::run);
    puzzles.push(day02::run);
    puzzles.push(day03::run);
    puzzles.push(day04::run);
    puzzles.push(day05::run);
    puzzles.push(day06::run);
    puzzles.push(day08::run);
    puzzles.push(day09::run);

    puzzles.iter().last().unwrap()();
}
