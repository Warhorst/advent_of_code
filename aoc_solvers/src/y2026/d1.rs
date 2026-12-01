use std::collections::HashMap;

use helpers::prelude::*;
use itertools::Itertools;

pub fn solve_a(input: &str) -> usize {
    let mut id_amount_map = HashMap::<usize, usize>::new();

    input.lines().map(parse::<usize>).for_each(|id| {
        id_amount_map
            .entry(id)
            .and_modify(|amount| *amount += 1)
            .or_insert(1);
    });

    let max_ids = id_amount_map
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .map(|val| val.0)
        .take(3)
        .collect::<Vec<_>>();

    max_ids[0] * max_ids[1] * max_ids[2]
}

pub fn solve_b(input: &str) -> usize {
    let mut id_amount_map = HashMap::<usize, usize>::new();

    input.lines().map(parse::<usize>).for_each(|id| {
        id_amount_map
            .entry(id)
            .and_modify(|amount| *amount += 1)
            .or_insert(1);
    });

    let max_ids = id_amount_map
        .into_iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .map(|val| val.0)
        .take(3)
        .collect::<Vec<_>>();

    max_ids[0] * max_ids[1] * max_ids[2]
}
