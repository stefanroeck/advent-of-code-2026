use std::collections::HashMap;

use crate::day_setup::Part;
use crate::day_setup::read_file;

pub fn run() {
    assert_eq!(solve(Part::SampleFirst, Strategy::Most), 186276);
    assert_eq!(solve(Part::First, Strategy::Most), 71020800);
    assert_eq!(solve(Part::SampleFirst, Strategy::Least), 193050);
    assert_eq!(solve(Part::First, Strategy::Least), 31507434);
}

enum Strategy {
    Most,
    Least,
}

fn solve(part: Part, strategy: Strategy) -> u32 {
    let input = read_file(1, part);
    let mut counts: HashMap<u32, usize> = HashMap::new();

    for line in input {
        if let Ok(n) = line.parse::<u32>() {
            counts.entry(n).and_modify(|x| *x += 1).or_insert(1);
        }
    }

    let mut entries: Vec<_> = counts.iter().collect();
    entries.sort_by(|a, b| match strategy {
        Strategy::Most => b.1.cmp(a.1),
        Strategy::Least => a.1.cmp(b.1),
    });

    let result: u32 = entries
        .get(..3)
        .expect("expected at least 3 elements in list")
        .iter()
        .map(|(number, _)| *number)
        .product::<u32>();

    println!("Result: {}", result);
    return result;
}
