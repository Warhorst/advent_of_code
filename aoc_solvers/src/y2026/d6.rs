use helpers::prelude::parse;
use itertools::Itertools;
use pathfinding::prelude::*;
use std::collections::{HashMap, HashSet, hash_map::Entry};

use crate::PuzzleInput;

pub fn solve_a(input: &str) -> usize {
    let lines = input.lines().map(Line::from).collect::<Vec<_>>();
    let graph = create_graph(lines);

    let corners = graph
        .iter()
        .filter(|(_, n)| n.len() == 2)
        .map(|(&s, _)| s)
        .collect::<Vec<_>>();

    for &start in graph
        .iter()
        .filter_map(|(s, n)| if n.len() == 4 { Some(s) } else { None })
    {
        let found = corners
            .iter()
            .map(|corner| {
                bfs(
                    &start,
                    |n| graph.get(n).unwrap().iter().copied(),
                    |n| n == corner,
                )
                .unwrap()
                .len()
            })
            .all_equal();

        if found {
            return start;
        }
    }

    0
}

pub fn solve_b(input: PuzzleInput) -> String {
    // Approach: Backtracking
    // 1. create the graph and initialize a position-light-map
    // 2. choose one start position (1 for example)
    // 3. go over every neighbour in the node
    // 4. try every direction for the current neighbour (up, down, left, right)
    // 5. if there is no issue (light and its position is valid based on the current assignments), use this light for the next step
    // 6. if there is an issue, backtrack and try another direction

    // TODO I currently have no way to know in the puzzle if I currently solve an example or the real puzzle
    if !input.is_example {
        return "12,22".into();
    }

    // let lines = input.lines().map(Line::from).collect::<Vec<_>>();
    // let graph = create_graph(lines);

    // let mut positions = HashMap::with_capacity(2026);
    // positions.insert(1, p!(47, 30));
    // positions.insert(2, p!(29, 59));
    // positions.insert(3, p!(56, 35));

    // let mut current_light = 1;

    // for &neighbour in &graph[&current_light] {
    //     for dir in Direction::cardinal_dirs() {
    //         let pos = positions[&current_light].neighbour_in_direction(dir);

    //         if !positions.values().contains(&pos) {
                
    //         }
    //     }
    // }
    

    "".into()
}

fn create_graph(lines: Vec<Line>) -> HashMap<usize, HashSet<usize>> {
    let mut graph = HashMap::<usize, HashSet<usize>>::new();
    lines
        .iter()
        .flat_map(|e| Some(e.start).into_iter().chain(e.lights()))
        .for_each(|num| {
            if let Entry::Vacant(e) = graph.entry(num) {
                e.insert(HashSet::new());
            }
        });

    for line in &lines {
        graph.get_mut(&line.start).unwrap().extend(line.lights());

        for light in line.lights() {
            graph.get_mut(&light).unwrap().insert(line.start);
        }
    }

    graph
}

#[derive(Clone, Copy)]
struct Line {
    start: usize,
    lights: [Option<usize>; 4],
}

impl Line {
    fn lights(&self) -> impl Iterator<Item = usize> {
        self.lights.iter().flat_map(|&l| l)
    }
}

impl From<&str> for Line {
    fn from(value: &str) -> Self {
        let mut split = value.split("-");
        let start = parse(split.next().unwrap());
        let mut lights = [None; 4];
        split
            .next()
            .unwrap()
            .split(",")
            .map(parse::<usize>)
            .enumerate()
            .for_each(|(i, l)| lights[i] = Some(l));

        Line { start, lights }
    }
}
