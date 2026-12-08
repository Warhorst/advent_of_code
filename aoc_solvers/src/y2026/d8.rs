use helpers::prelude::parse;

pub fn solve_a(input: &str) -> String {
    let mut lines = input.lines();
    let mut seed = lines
        .next()
        .unwrap()
        .replace("Seed: ", "")
        .chars()
        .collect::<Vec<_>>();

    let start = parse::<usize>(&lines.next().unwrap().replace("Password start: ", ""));
    let length = parse::<usize>(&lines.next().unwrap().replace("Password length: ", ""));

    let mut i = 1;

    while seed.len() < start + length {
        let iter = seed
            .iter()
            .copied()
            .skip(i - 1)
            .take(i)
            .rev()
            .collect::<Vec<_>>();
        seed.extend(iter);

        i += 1;
    }

    seed.into_iter().skip(start - 1).take(length).collect()
}

pub fn solve_b(_input: &str) -> String {
    "".into()
}
