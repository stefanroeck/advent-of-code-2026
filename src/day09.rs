use crate::day_setup::{Part, read_file};

pub fn run() {
    // part 1
    let input = "
...#..
......
F...F.
L..7..
......
...#..
";
    assert_eq!(
        solve(&input.trim().lines().map(str::to_owned).collect()),
        290521
    );

    let input = "
F-7
|#|
L-J
";
    assert_eq!(
        solve(
            &input
                .trim()
                .lines()
                .map(str::to_owned)
                .collect::<Vec<String>>()
        ),
        50104
    );

    let input = "
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
    ";
    assert_eq!(
        solve(
            &input
                .trim()
                .lines()
                .map(str::to_owned)
                .collect::<Vec<String>>()
        ),
        1853455
    );

    let file_data = read_file(9, Part::First);
    assert_eq!(solve(&file_data), 7875755811);
}

#[derive(Debug)]
struct Grid<'a> {
    data: &'a mut Vec<String>,
}

impl Grid<'_> {
    fn at(self: &Self, pos: (usize, usize)) -> char {
        self.data.get(pos.1).unwrap().chars().nth(pos.0).unwrap()
    }

    fn get(self: &Self, pos: (usize, usize)) -> Option<char> {
        if pos.0 > self.width() - 1 || pos.1 > self.height() - 1 {
            return Option::None;
        }
        Option::Some(self.at(pos))
    }

    fn set(&mut self, pos: (usize, usize), new_char: char) {
        let line = self.data.get_mut(pos.1).unwrap();
        let mut chars = line.chars().collect::<Vec<_>>();
        let old_char = chars.get_mut(pos.0).unwrap();
        *old_char = new_char;
        *line = chars.into_iter().collect::<String>();
    }

    fn width(self: &Self) -> usize {
        self.data.get(0).map_or(0, |c| c.len())
    }

    fn height(self: &Self) -> usize {
        self.data.len()
    }

    fn to_string(&self) -> String {
        self.data.join("\n")
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;

    #[test]
    fn at_and_size() {
        let grid = Grid {
            data: &mut vec![String::from("Hi 12"), String::from("folks")],
        };

        assert_eq!(grid.at((0, 0)), 'H');
        assert_eq!(grid.at((1, 0)), 'i');
        assert_eq!(grid.at((0, 1)), 'f');
        assert_eq!(grid.at((4, 1)), 's');
        assert_eq!(grid.width(), 5);
        assert_eq!(grid.height(), 2);
    }

    #[test]
    fn set_and_get() {
        let mut grid = Grid {
            data: &mut vec![String::from("abc"), String::from("123")],
        };

        grid.set((0, 0), 'x');
        grid.set((1, 0), 'y');
        grid.set((2, 0), 'z');
        assert_eq!(grid.at((0, 0)), 'x');
        assert_eq!(grid.at((1, 0)), 'y');
        assert_eq!(grid.at((2, 0)), 'z');
        assert_eq!(grid.at((0, 1)), '1');
        assert_eq!(grid.at((1, 1)), '2');
        assert_eq!(grid.at((2, 1)), '3');
    }
}

fn solve(input: &Vec<String>) -> u64 {
    let mut mutable_input = input.clone();
    let mut grid = Grid {
        data: &mut mutable_input,
    };
    let mut modified = true;
    while modified {
        modified = false;
        for y in 0..grid.height() {
            for x in 0..grid.width() {
                if grid.at((x, y)) != '.' {
                    continue;
                };

                let left = x.checked_sub(1).and_then(|x1| grid.get((x1, y)));
                let top = y.checked_sub(1).and_then(|y1| grid.get((x, y1)));
                let right = grid.get((x + 1, y));
                let bottom = grid.get((x, y + 1));

                let new_center = Trace::compatible_trace(
                    top.and_then(Trace::from_char),
                    right.and_then(Trace::from_char),
                    bottom.and_then(Trace::from_char),
                    left.and_then(Trace::from_char),
                );
                if let Some(trace) = new_center {
                    grid.set((x, y), trace.to_char());
                    modified = true;
                }
            }
        }
    }

    println!("{}", grid.to_string());

    let mut sum: u64 = 0;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let trace = Trace::from_char(grid.at((x, y)));
            if let Some(t) = trace {
                if *t != Trace::Damaged {
                    sum += t.print_time_for_position((x, y)) as u64;
                }
            }
        }
    }
    sum
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum Trace {
    Damaged,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
    Vertical,
    Horizontal,
}

impl Trace {
    const ALL: [Self; 7] = [
        Self::Damaged,
        Self::BelowRight,
        Self::BelowLeft,
        Self::AboveRight,
        Self::AboveLeft,
        Self::Vertical,
        Self::Horizontal,
    ];

    fn to_char(&self) -> char {
        match self {
            Trace::Damaged => '.',
            Trace::BelowRight => 'F',
            Trace::BelowLeft => '7',
            Trace::AboveRight => 'L',
            Trace::AboveLeft => 'J',
            //Trace::Obstruction => '#', --> Option::None
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
        }
    }

    fn print_time(&self) -> usize {
        match self {
            Trace::Damaged => 0,
            Trace::BelowRight => 5,
            Trace::BelowLeft => 7,
            Trace::AboveRight => 11,
            Trace::AboveLeft => 13,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
        }
    }

    fn print_time_for_position(&self, pos: (usize, usize)) -> usize {
        (1 + 1000 * pos.0 + pos.1) * self.print_time()
    }

    fn connects_down(&self) -> bool {
        [Trace::BelowRight, Trace::BelowLeft, Trace::Vertical].contains(self)
    }

    fn connects_up(&self) -> bool {
        [Trace::AboveRight, Trace::AboveLeft, Trace::Vertical].contains(self)
    }

    fn connects_left(&self) -> bool {
        [Trace::BelowLeft, Trace::AboveLeft, Trace::Horizontal].contains(self)
    }

    fn connects_right(&self) -> bool {
        [Trace::BelowRight, Trace::AboveRight, Trace::Horizontal].contains(self)
    }

    fn is_open(&self) -> bool {
        *self == Self::Damaged
    }
    fn is_not_open(&self) -> bool {
        !self.is_open()
    }

    fn compatible_trace(
        top: Option<&Trace>,
        right: Option<&Trace>,
        bottom: Option<&Trace>,
        left: Option<&Trace>,
    ) -> Option<Trace> {
        // first check existing neighbouring traces
        if right.is_some_and(Trace::connects_left) && bottom.is_some_and(Trace::connects_up) {
            return Some(Self::BelowRight); //F
        }
        if left.is_some_and(Trace::connects_right) && bottom.is_some_and(Trace::connects_up) {
            return Some(Self::BelowLeft); //7
        }
        if right.is_some_and(Trace::connects_left) && top.is_some_and(Trace::connects_down) {
            return Some(Self::AboveRight); //'L'
        }
        if left.is_some_and(Trace::connects_right) && top.is_some_and(Trace::connects_down) {
            return Some(Self::AboveLeft); //'J'
        }
        if left.is_some_and(Trace::connects_right) && right.is_some_and(Trace::connects_left) {
            return Some(Self::Horizontal); //'-'
        }
        if top.is_some_and(Trace::connects_down) && bottom.is_some_and(Trace::connects_up) {
            return Some(Self::Vertical); // '|'
        }

        // Second check for traces where only a single trace type is possible, eg in corners
        if left.is_none_nor_open_nor(Trace::connects_right)
            && top.is_none_nor_open_nor(Trace::connects_down)
            && right.is_some_or_open_and(Trace::connects_left)
            && bottom.is_some_or_open_and(Trace::connects_up)
        {
            return Some(Self::BelowRight); //F
        } else if right.is_none_nor_open_nor(Trace::connects_left)
            && top.is_none_nor_open_nor(Trace::connects_down)
            && left.is_some_or_open_and(Trace::connects_right)
            && bottom.is_some_or_open_and(Trace::connects_up)
        {
            return Some(Self::BelowLeft); //7
        } else if left.is_none_nor_open_nor(Trace::connects_right)
            && bottom.is_none_nor_open_nor(Trace::connects_up)
            && right.is_some_or_open_and(Trace::connects_left)
            && top.is_some_or_open_and(Trace::connects_down)
        {
            return Some(Self::AboveRight); //'L'
        } else if right.is_none_nor_open_nor(Trace::connects_left)
            && bottom.is_none_nor_open_nor(Trace::connects_up)
            && left.is_some_or_open_and(Trace::connects_right)
            && top.is_some_or_open_and(Trace::connects_down)
        {
            return Some(Self::AboveLeft); //'J'
        } else if bottom.is_none_nor_open_nor(Trace::connects_up)
            && top.is_none_nor_open_nor(Trace::connects_down)
            && left.is_some_or_open_and(Trace::connects_right)
            && right.is_some_or_open_and(Trace::connects_left)
        {
            return Some(Self::Horizontal); //'-'
        } else if left.is_none_nor_open_nor(Trace::connects_right)
            && right.is_none_nor_open_nor(Trace::connects_left)
            && top.is_some_or_open_and(Trace::connects_down)
            && bottom.is_some_or_open_and(Trace::connects_up)
        {
            return Some(Self::Vertical);
        } else {
            return None;
        }
    }

    fn from_char<'a>(c: char) -> Option<&'a Trace> {
        Trace::ALL.iter().find(|trace| trace.to_char() == c)
    }
}

trait OptionTraceExt {
    fn is_some_or_open_and(&self, pred: impl FnOnce(&Trace) -> bool) -> bool;
    fn is_none_nor_open_nor(&self, pred: impl FnOnce(&Trace) -> bool) -> bool;
}

impl OptionTraceExt for Option<&Trace> {
    fn is_some_or_open_and(&self, pred: impl FnOnce(&Trace) -> bool) -> bool {
        self.is_some_and(|c| pred(&c) || c.is_open())
    }

    fn is_none_nor_open_nor(&self, pred: impl FnOnce(&Trace) -> bool) -> bool {
        self.is_none_or(|f| f.is_not_open() && !pred(&f))
    }
}
