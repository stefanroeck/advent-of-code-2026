use crate::day_setup::Part;
use crate::day_setup::read_file;

pub fn run() {
    let input = read_file(2, Part::First)
        .get(0)
        .expect("Expected first row")
        .clone();

    assert_eq!(solve_part1("obbvb"), 16);
    assert_eq!(solve_part1("roygbv"), 11);
    assert_eq!(solve_part1("vbgyor"), 30);
    assert_eq!(solve_part1("vvvvvv"), 35);
    assert_eq!(solve_part1(&input), 3368);

    assert_eq!(solve_part2("rybryb"), 32); //rrbbyy
    assert_eq!(solve_part2("vrvbvg"), 33); //rvvvbg
    assert_eq!(solve_part2("groovyyoyo"), 55);
    assert_eq!(solve_part2("roygbvroygbvroygbv"), 103);
    assert_eq!(solve_part2(&input), 5629);
}

fn solve_part1(program: &str) -> usize {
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

fn solve_part2(program: &str) -> usize {
    let ops_by_distance = vec!['r', 'v', 'b', 'g', 'y', 'o'];
    let mut optimized_program = String::from("");
    for op in ops_by_distance {
        let count = program.chars().filter(|&c| c == op).count();
        optimized_program.push_str(&op.to_string().repeat(count));
    }

    return solve_part1(&optimized_program);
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
