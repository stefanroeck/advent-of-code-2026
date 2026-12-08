struct Input {
    seed: String,
    password_start: usize,
    password_length: usize,
}

pub fn run() {
    // part 1
    assert_eq!(
        solve(&Input {
            seed: String::from("abcde"),
            password_start: 60,
            password_length: 8,
        }),
        "dceacbed"
    );
    assert_eq!(
        solve(&Input {
            seed: String::from("qwdbpkgr"),
            password_start: 1614,
            password_length: 16,
        }),
        "pwdqrbdgkpbqrgkp"
    );
}

fn solve(input: &Input) -> String {
    let mut search = input.seed.clone();
    let mut step: usize = 0;
    while search.len() < (input.password_start + input.password_length) {
        step += 1;
        let appendix = search.get(step - 1..step - 1 + step).unwrap();
        let reversed = appendix.chars().rev().collect::<String>();
        search.push_str(&reversed);
    }
    String::from(
        search
            .get(input.password_start - 1..(input.password_start + input.password_length) - 1)
            .unwrap(),
    )
}
