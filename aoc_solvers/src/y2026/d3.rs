use helpers::prelude::*;
use std::collections::HashSet;

pub fn solve_a(input: &str) -> usize {
    let board = Board::<bool>::from_str_using_mapping(input, |c| c == '#').unwrap();
    let mut num_squares = 0;

    for (is_tree, pos) in board.tiles_and_positions() {
        if !is_tree {
            continue;
        }

        let mut i = 1;
        loop {
            if !(board.pos_in_bounds(pos + (i, 0))
                && board.pos_in_bounds(pos + (0, i))
                && board.pos_in_bounds(pos + (i, i)))
            {
                break;
            }

            if board[pos + (i, 0)] && board[pos + (0, i)] && board[pos + (i, i)] {
                num_squares += 1
            }

            i += 1
        }
    }

    num_squares
}

pub fn solve_b(input: &str) -> usize {
    let board = Board::<bool>::from_str_using_mapping(input, |c| c == '#').unwrap();
    let mut squares = HashSet::new();

    for (is_tree, pos) in board.tiles_and_positions() {
        if !is_tree {
            continue;
        }

        let mut i = 1;
        loop {
            for s in create_squares(pos, i) {
                if square_in_bounds(s, &board) && board_contains_square(s, &board) {
                    squares.insert(s);
                }
            }

            i += 1;

            if i as usize > board.width {
                break;
            }
        }
    }

    squares.len()
}

fn create_squares(
    pos: Position,
    distance: isize,
) -> impl Iterator<Item = Square> {
    let mut current_square = Square::new(
        pos,
        pos + (distance, 0),
        pos + (distance, distance),
        pos + (0, distance),
    );
    let mut squares: Vec<Square> = vec![current_square];

    for _ in 1..distance {
        let new = Square::new(
            current_square.top_left,
            current_square.top_right + (-1, 1),
            current_square.bottom_right + (-2, 0),
            current_square.bottom_left + (-1, -1),
        );
        squares.push(new);
        current_square = new;
    }

    squares.into_iter()
}

fn square_in_bounds(
    square: Square,
    board: &Board<bool>,
) -> bool {
    board.pos_in_bounds(square.top_left)
        && board.pos_in_bounds(square.top_right)
        && board.pos_in_bounds(square.bottom_right)
        && board.pos_in_bounds(square.bottom_left)
}

fn board_contains_square(
    square: Square,
    board: &Board<bool>,
) -> bool {
    board[square.top_left]
        && board[square.top_right]
        && board[square.bottom_right]
        && board[square.bottom_left]
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
struct Square {
    top_left: Position,
    top_right: Position,
    bottom_right: Position,
    bottom_left: Position,
}

impl Square {
    fn new(
        top_left: Position,
        top_right: Position,
        bottom_right: Position,
        bottom_left: Position,
    ) -> Self {
        Square {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        }
    }
}
