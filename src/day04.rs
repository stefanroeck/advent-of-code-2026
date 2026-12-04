use std::collections::HashSet;

use crate::day_setup::{Part, read_file};

pub fn run() {
    assert_eq!(solve_part("v?y"), 3); //vry
    assert_eq!(solve_part("rgbrgbrgbr"), 3); //rgb
    assert_eq!(solve_part("?rv"), 2); //vr
    assert_eq!(solve_part("o??v???y"), 5); // ovyvo
    assert_eq!(solve_part("??bg?v??"), 4); // bvbg
    assert_eq!(solve_part("??b?????"), 1); // b
    assert_eq!(solve_part("???"), 1); // r

    assert_eq!(solve_part("roygbv"), 6);
    assert_eq!(solve_part("?o??r?b"), 4); // roby

    let file_data = read_file(4, Part::SampleFirst);
    assert_eq!(solve_part(&file_data.join("\n")), 16);

    let file_data = read_file(4, Part::First);
    assert_eq!(solve_part(&file_data.join("\n")), 8073);
}

fn solve_part(barcode_str: &str) -> usize {
    let barcodes: Vec<&str> = barcode_str.split("\n").collect();
    let mut instruction_count: usize = 0;
    for barcode in barcodes {
        if distinct_colors(barcode) <= 1 {
            instruction_count += 1;
            continue;
        }
        for len in 2..=barcode.len() {
            if len > barcode.len() {
                panic!("no solution found found for {}", barcode);
            }
            // fill up barcode with beginning, if length doesn't divide len for equally sized chunks
            let barcode_to_check = match barcode.len() % len {
                0 => barcode,
                n => &(String::from(barcode) + &barcode[n..len]),
            };
            let barcode_chars = barcode_to_check.chars().collect::<Vec<char>>();
            let chunks: Vec<&[char]> = barcode_chars.chunks(len).collect();
            let mut chars_in_chunk_alligned = true;
            for pos in 0..len {
                let distinct_chars_at_pos: Vec<char> = chunks
                    .iter()
                    .map(|c| c[pos])
                    .collect::<HashSet<_>>()
                    .into_iter()
                    .collect();
                if distinct_chars_at_pos.len() > 2
                    || (distinct_chars_at_pos.len() == 2 && !distinct_chars_at_pos.contains(&'?'))
                {
                    chars_in_chunk_alligned = false;
                    break;
                }
            }
            if chars_in_chunk_alligned {
                instruction_count += len;
                break;
            }
        }
    }

    return instruction_count;
}

fn distinct_chars(s: &str) -> Vec<char> {
    s.chars().collect::<HashSet<_>>().into_iter().collect()
}

fn distinct_colors(barcode: &str) -> usize {
    distinct_chars(barcode)
        .iter()
        .filter(|&c| *c != '?')
        .count()
}
