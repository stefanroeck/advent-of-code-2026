use crate::day_setup::{Part, read_file};

const INPUT1: &str = "#...#
.....
.....
.....
#...#
";

const INPUT2: &str = ".#..#
.....
.....
.#..#
.....
";

const INPUT3: &str = ".....
.....
.##..
.##..
.....
";
const INPUT4: &str = "#.###
.##.#
##.##
.#.#.
.##.#
";

const INPUT5: &str = "#..#
.##.
.##.
#..#
";
const INPUT6: &str = "#...#
.....
..#.#
.....
#.#.#
";
const INPUT7: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
const INPUT8: &str = "#.#.#
.....
#.#.#
.....
#.#.#
";

const INPUT9: &str = "#####
#####
#####
#####
#####
";

pub fn run() {
    assert_eq!(solve_part(INPUT1, false), 1);
    assert_eq!(solve_part(INPUT2, false), 1);
    assert_eq!(solve_part(INPUT3, false), 1);
    assert_eq!(solve_part(INPUT4, false), 1);

    assert_eq!(solve_part(INPUT5, false), 2);
    assert_eq!(solve_part(INPUT6, false), 2);
    assert_eq!(solve_part(INPUT7, false), 2);

    assert_eq!(solve_part(INPUT8, false), 5);
    assert_eq!(solve_part(INPUT9, false), 30);

    let file_data = read_file(3, Part::First);
    assert_eq!(solve_part(&file_data.join("\n"), false), 292);
}

struct Square {
    top_left: (usize, usize),
    bottom_right: (usize, usize),
}

impl Square {
    fn corners(self: &Self) -> Vec<(usize, usize)> {
        return vec![
            self.top_left,
            (self.bottom_right.0, self.top_left.1), // top_right
            self.bottom_right,
            (self.top_left.0, self.bottom_right.1), // bottom_left
        ];
    }
}

fn solve_part(forest: &str, with_rotation: bool) -> usize {
    let rows: Vec<_> = forest.trim().split('\n').collect();
    let col_count = rows.first().expect("1st row expected").len();
    let row_count = rows.len();

    let mut tree_tuples: Vec<(usize, usize)> = Vec::new();

    for x in 0..col_count {
        for y in 0..row_count {
            if rows[x].chars().collect::<Vec<_>>()[y] == '#' {
                tree_tuples.push((x, y));
            }
        }
    }

    let mut squares: Vec<Square> = Vec::new();
    for (index, first_tuple) in tree_tuples.iter().enumerate() {
        for second_tuple in tree_tuples.get((index + 1)..).unwrap() {
            if is_square(first_tuple, second_tuple) {
                let potential_square = Square {
                    top_left: *first_tuple,
                    bottom_right: *second_tuple,
                };
                if contains_all_corners(&potential_square, &tree_tuples) {
                    squares.push(potential_square);
                }
            }
        }
    }

    return squares.len();
}

fn contains_all_corners(square: &Square, tree_tuples: &Vec<(usize, usize)>) -> bool {
    let corners = square.corners();
    return corners.iter().all(|corner| tree_tuples.contains(corner));
}

fn is_square(first: &(usize, usize), second: &(usize, usize)) -> bool {
    return second.0 > first.0 && second.1 > first.1 && second.0 - first.0 == second.1 - first.1;
}
