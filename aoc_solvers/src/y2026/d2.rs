use std::cmp::Ordering;

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn solve_a(input: &str) -> usize {
    let mut current_position = 'r';
    let mut distance = 0;

    for pos in input.chars().filter(|c| c.is_ascii_alphabetic()) {
        distance += distance_to(current_position, pos);
        current_position = pos;
    }

    distance
}

fn index_in_pattern(pos: char) -> usize {
    PATTERN
        .into_iter()
        .enumerate()
        .find_map(|(i, c)| if c == pos { Some(i) } else { None })
        .unwrap()
}

pub fn solve_b(input: &str) -> usize {
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];
    let index = |pos: char| {
        order
            .into_iter()
            .enumerate()
            .find_map(|(i, c)| if c == pos { Some(i) } else { None })
            .unwrap()
    };

    let mut positions = input
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect::<Vec<_>>();

    positions.sort_by_key(|a| index(*a));

    let mut current_position = 'r';
    let mut distance = 0;

    for pos in positions {
        distance += distance_to(current_position, pos);
        current_position = pos;
    }

    distance
}

fn distance_to(
    current: char,
    next: char,
) -> usize {
    let current_index = index_in_pattern(current);
    let next_index = index_in_pattern(next);

    match current_index.cmp(&next_index) {
        Ordering::Less => next_index - current_index,
        Ordering::Equal => 6,
        Ordering::Greater => 6 - (current_index - next_index),
    }
}
