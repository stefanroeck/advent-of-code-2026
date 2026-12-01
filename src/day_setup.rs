use std::fs;

pub enum Part {
    SampleFirst,
    SampleSecond,
    First,
    Second,
}

pub fn read_file(day: u32, part: Part) -> Vec<String> {
    let suffix = match part {
        Part::SampleFirst => "00a",
        Part::SampleSecond => "00b",
        Part::First => "01",
        Part::Second => "02",
    };
    let prefix = match day {
        0..9 => format!("0{day}"),
        d => d.to_string(),
    };

    let name = format!("./inputs/day{prefix}_{suffix}.txt");
    let content = fs::read_to_string(&name).expect(&format!("error reading file {name}"));
    let lines: Vec<String> = content.lines().map(str::to_owned).collect();
    println!("Read {} lines from {}", lines.len(), name);
    return lines;
}
