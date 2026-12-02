use crate::day_setup::Part;
use crate::day_setup::read_file;

pub fn run() {
    let input = read_file(2, Part::First)
        .get(0)
        .expect("Expected first row")
        .clone();

    assert_eq!(solve("obbvb"), 16);
    assert_eq!(solve("roygbv"), 11);
    assert_eq!(solve("vbgyor"), 30);
    assert_eq!(solve("vvvvvv"), 35);
    assert_eq!(solve(&input), 3368);
}

fn solve(program: &str) -> usize {
    let mut input_iter = RepeatingChars {
        chars: vec!['r', 'o', 'y', 'g', 'b', 'v'],
        current: 0,
    };
    let mut total_dist = 0;
    for op in program.chars() {
        loop {
            if let Some(n) = input_iter.next() {
                total_dist += 1;
                if n == op {
                    break;
                }
            }
        }
    }
    return total_dist;
}

struct RepeatingChars {
    current: usize,
    chars: Vec<char>,
}

impl Iterator for RepeatingChars {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        self.current = (self.current + 1) % self.chars.len();
        return self.chars.get(self.current).copied();
    }
}
