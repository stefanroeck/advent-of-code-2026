use std::collections::HashSet;

pub fn run() {
    assert_eq!(solve("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    assert_eq!(
        solve("[/3] [*9] [1->9] [*6] [bksp] [oct] [3] [0->9] [6]"),
        20946
    );
}

#[derive(Debug)]
enum Operand {
    Append(u32),
    Mult(u32),
    Div(u32),
    Transf(u32, u32),
    Oct(),
    Bksp(),
}

impl Operand {
    fn apply(self: &Self, input: u32) -> u32 {
        match self {
            Operand::Append(n) => (input * 10) + n,
            Operand::Mult(n) => input * n,
            Operand::Div(n) => input / n,
            Operand::Transf(old, new) => input
                .to_string()
                .replace(&old.to_string(), &new.to_string())
                .parse::<u32>()
                .unwrap(),
            Operand::Oct() => {
                let octal = format!("{:o}", input);
                octal.parse::<u32>().unwrap()
            }
            Operand::Bksp() => input / 10,
        }
    }
}

const BUTTON_COUNT: u32 = 3;

fn solve(buttons: &str) -> u32 {
    let operands: Vec<Operand> = buttons
        .split(" ")
        .map(|b| b.trim_start_matches("[").trim_end_matches("]"))
        .map(|b| to_button(b))
        .collect();

    let mut numbers: HashSet<u32> = HashSet::new();
    let mut display: u32 = 0;
    find_numbers(&mut display, &operands, &mut numbers, 1);

    println!("{:?}", numbers);

    return numbers.iter().sum();
}

fn find_numbers(
    display: &mut u32,
    operands: &Vec<Operand>,
    numbers: &mut HashSet<u32>,
    level: u32,
) {
    if level > BUTTON_COUNT {
        return;
    }
    for op in operands {
        let mut new_display = op.apply(*display);
        numbers.insert(new_display);
        find_numbers(&mut new_display, operands, numbers, level + 1);
    }
}

fn to_button(s: &str) -> Operand {
    if s.len() == 1 {
        Operand::Append(s.parse::<u32>().unwrap())
    } else if s.starts_with("*") {
        Operand::Mult(s[1..].parse::<u32>().unwrap())
    } else if s.starts_with("/") {
        Operand::Div(s[1..].parse::<u32>().unwrap())
    } else if s.contains("->") {
        let from = s[0..1].parse::<u32>().unwrap();
        let to = s[3..].parse::<u32>().unwrap();
        Operand::Transf(from, to)
    } else if s == "oct" {
        Operand::Oct()
    } else if s == "bksp" {
        Operand::Bksp()
    } else {
        panic!("No operand found for {s}");
    }
}
