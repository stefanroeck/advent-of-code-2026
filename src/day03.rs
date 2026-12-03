use std::{
    collections::HashSet,
    hash::{Hash, Hasher},
};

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

const INPUT10: &str = ".#...
....#
.....
#....
...#.
";
const INPUT11: &str = "..#..
.....
#...#
.....
..#..
";
const INPUT12: &str = "....#..
.......
#......
.......
......#
.......
..#....
";
const INPUT13: &str = "#######
#######
#######
#######
#######
#######
#######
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

    assert_eq!(solve_part(INPUT1, true), 1);
    assert_eq!(solve_part(INPUT10, true), 1);
    assert_eq!(solve_part(INPUT11, true), 1);
    assert_eq!(solve_part(INPUT12, true), 1);
    assert_eq!(solve_part(INPUT4, true), 5);
    assert_eq!(solve_part(INPUT13, true), 196);
    assert_eq!(solve_part(&file_data.join("\n"), true), 1021);
}

struct Square {
    corner1: (usize, usize),
    corner2: (usize, usize),
    corner3: (usize, usize),
    corner4: (usize, usize),
}

impl PartialEq for Square {
    fn eq(&self, other: &Self) -> bool {
        return self.corners().len() == other.corners().len()
            && self.corners().iter().all(|c| other.corners().contains(c));
    }
}
impl Eq for Square {}

impl Hash for Square {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.corners()
            .iter()
            .map(|(x, y)| *x + *y)
            .product::<usize>()
            .hash(state);
    }
}

impl Square {
    fn corners(self: &Self) -> Vec<(usize, usize)> {
        return vec![self.corner1, self.corner2, self.corner3, self.corner4];
    }

    fn from(top_left: (usize, usize), bottom_right: (usize, usize)) -> Self {
        Self {
            corner1: top_left,
            corner2: (bottom_right.0, top_left.1), // top_right
            corner3: bottom_right,
            corner4: (top_left.0, bottom_right.1), // bottom_left
        }
    }

    fn from_if_positive(
        corner1: (usize, usize),
        corner2: (usize, usize),
        corner3: (i32, i32),
        corner4: (i32, i32),
    ) -> Option<Self> {
        let all_positive = vec![corner3, corner4]
            .iter()
            .all(|(x, y)| *x >= 0 && *y >= 0);
        if all_positive {
            return Some(Self {
                corner1: (corner1),
                corner2: (corner2),
                corner3: to_usize(corner3),
                corner4: to_usize(corner4),
            });
        }
        return None;
    }
}

fn to_usize(t: (i32, i32)) -> (usize, usize) {
    (t.0 as usize, t.1 as usize)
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

    let mut squares: HashSet<Square> = HashSet::new();
    for (index, first) in tree_tuples.iter().enumerate() {
        for second in tree_tuples.get((index + 1)..).unwrap() {
            if is_square(first, second) {
                let potential_square = Square::from(*first, *second);
                if contains_all_corners(&potential_square, &tree_tuples) {
                    squares.insert(potential_square);
                }
            } else if with_rotation {
                if first.0 == second.0 || first.1 == second.1 {
                    continue; // only rotated squares!
                }

                // calculate vectors between points
                let v1 = (
                    (second.0 as i32 - first.0 as i32),
                    (second.1 as i32 - first.1 as i32),
                );
                let v2 = (-v1.1, v1.0); // orthogonal vector
                let corner3 = (first.0 as i32 + v2.0, first.1 as i32 + v2.1);
                let corner4 = (corner3.0 + v1.0, corner3.1 + v1.1);

                match Square::from_if_positive(*first, *second, corner3, corner4) {
                    None => {}
                    Some(potential_square) => {
                        if contains_all_corners(&potential_square, &tree_tuples) {
                            squares.insert(potential_square);
                        }
                    }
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
