use std::collections::{HashMap, HashSet};

pub fn run() {
    // part 1
    assert_eq!(
        solve("[9] [*9] [/2] [1->9] [oct] [bksp]", Limit::Buttoncount(3)),
        4268
    );
    assert_eq!(
        solve(
            "[/3] [*9] [1->9] [*6] [bksp] [oct] [3] [0->9] [6]",
            Limit::Buttoncount(3)
        ),
        20946
    );

    //part 2
    assert_eq!(
        solve("[9] [*9] [/2] [1->9] [oct] [bksp]", Limit::Displaylength(4)),
        35332647
    );

    assert_eq!(
        solve(
            "[/3] [*9] [1->9] [*6] [bksp] [oct] [3] [0->9] [6]",
            Limit::Displaylength(4)
        ),
        38466243
    )
}

enum Limit {
    Buttoncount(u32),
    Displaylength(u32),
}

#[derive(Debug, PartialEq, Eq, Hash)]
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

fn solve(buttons: &str, limit: Limit) -> u32 {
    let operands = to_operands(buttons);

    let mut numbers: HashMap<u32, HashSet<&Operand>> = HashMap::new();
    let mut display: u32 = 0;
    find_numbers(&mut display, &operands, &mut numbers, 1, &limit);

    return numbers.keys().sum();
}

fn find_numbers<'a>(
    display: &mut u32,
    operands: &'a Vec<Operand>,
    numbers: &mut HashMap<u32, HashSet<&'a Operand>>,
    level: u32,
    limit: &Limit,
) {
    if let Limit::Buttoncount(max) = limit
        && level > *max
    {
        return;
    }

    for op in operands {
        let mut new_display = op.apply(*display);
        if let Limit::Displaylength(max_display_length) = limit
            && new_display.to_string().len() as u32 > *max_display_length
        {
            // it only gets longer, so doesn't make sense to descent into next level
            continue;
        }

        if *display == new_display {
            // ignore noops
            continue;
        }

        if let Some(n) = numbers.get(&new_display)
            && n.contains(op)
        {
            // continue if we already applied the operand on the number once
            continue;
        }

        let existing = numbers.entry(new_display).or_insert(HashSet::new());
        existing.insert(op);

        find_numbers(&mut new_display, operands, numbers, level + 1, limit);
    }
}

fn to_operands(s: &str) -> Vec<Operand> {
    s.split(" ")
        .map(|b| b.trim_start_matches("[").trim_end_matches("]"))
        .map(|b| to_operand(b))
        .collect()
}

fn to_operand(s: &str) -> Operand {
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
