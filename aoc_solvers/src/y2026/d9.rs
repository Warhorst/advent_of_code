use pad::{board::Board, direction::Direction};
use proc_macros::tile;

pub fn solve_a(input: &str) -> usize {
    let mut board = Board::<Tile>::from(input);

    let new_board = loop {
        let mut new_board = board.clone();

        board
            .tiles_and_positions()
            .filter(|(t, _)| **t == Tile::Damaged)
            .for_each(|(_, pos)| {
                let left = board
                    .get_tile(pos.neighbour_in_direction(Direction::XM))
                    .copied();
                let right = board
                    .get_tile(pos.neighbour_in_direction(Direction::XP))
                    .copied();
                let up = board
                    .get_tile(pos.neighbour_in_direction(Direction::YM))
                    .copied();
                let down = board
                    .get_tile(pos.neighbour_in_direction(Direction::YP))
                    .copied();

                let possible_tiles = Tile::setable_tiles()
                    .into_iter()
                    .filter(|t| Tile::tile_possible(*t, left, right, up, down))
                    .collect::<Vec<_>>();

                if possible_tiles.len() == 1 {
                    new_board.set_tile(pos, possible_tiles[0]).unwrap();
                }
            });

        if board == new_board {
            break new_board;
        } else {
            board = new_board
        }
    };

    new_board
        .tiles_and_positions()
        .filter(|(t, _)| t.setable())
        .map(|(t, pos)| {
            let print_time = t.print_time();
            let factor = 1 + pos.y as usize + pos.x as usize * 1000;
            print_time * factor
        })
        .sum()
}

pub fn solve_b(_input: &str) -> usize {
    0
}

#[tile]
enum Tile {
    #[t('.')]
    Damaged,
    #[t('#')]
    Obstruction,
    #[t('|')]
    Vertical,
    #[t('-')]
    Horizontal,
    #[t('F')]
    BelowRight,
    #[t('7')]
    BelowLeft,
    #[t('L')]
    AboveRight,
    #[t('J')]
    AboveLeft,
}

impl Tile {
    fn setable_tiles() -> [Tile; 6] {
        [
            Tile::AboveRight,
            Tile::AboveLeft,
            Tile::BelowRight,
            Tile::BelowLeft,
            Tile::Horizontal,
            Tile::Vertical,
        ]
    }

    fn setable(&self) -> bool {
        !matches!(*self, Tile::Damaged | Tile::Obstruction)
    }

    fn print_time(&self) -> usize {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::BelowRight => 5,
            Tile::BelowLeft => 7,
            Tile::AboveRight => 11,
            Tile::AboveLeft => 13,
            _ => unimplemented!("only setable tiles"),
        }
    }

    fn tile_possible(
        tile: Tile,
        left: Option<Tile>,
        right: Option<Tile>,
        up: Option<Tile>,
        down: Option<Tile>,
    ) -> bool {
        use Tile::*;
        match tile {
            // F, top left
            BelowRight => {
                matches!(
                    up,
                    None | Some(AboveRight)
                        | Some(AboveLeft)
                        | Some(Horizontal)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    left,
                    None | Some(AboveLeft)
                        | Some(BelowLeft)
                        | Some(Vertical)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    right,
                    Some(AboveLeft) | Some(BelowLeft) | Some(Horizontal) | Some(Damaged)
                ) && matches!(
                    down,
                    Some(AboveRight) | Some(AboveLeft) | Some(Vertical) | Some(Damaged)
                )
            }
            // 7, top right
            BelowLeft => {
                matches!(
                    up,
                    None | Some(AboveRight)
                        | Some(AboveLeft)
                        | Some(Horizontal)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    right,
                    None | Some(AboveRight)
                        | Some(BelowRight)
                        | Some(Vertical)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    left,
                    Some(AboveRight) | Some(BelowRight) | Some(Horizontal) | Some(Damaged)
                ) && matches!(
                    down,
                    Some(AboveRight) | Some(AboveLeft) | Some(Vertical) | Some(Damaged)
                )
            }
            // L, below left
            AboveRight => {
                matches!(
                    left,
                    None | Some(AboveLeft)
                        | Some(BelowLeft)
                        | Some(Vertical)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    down,
                    None | Some(BelowLeft)
                        | Some(BelowRight)
                        | Some(Horizontal)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    up,
                    Some(BelowLeft) | Some(BelowRight) | Some(Vertical) | Some(Damaged)
                ) && matches!(
                    right,
                    Some(AboveLeft) | Some(BelowLeft) | Some(Horizontal) | Some(Damaged)
                )
            }
            // J, below right
            AboveLeft => {
                matches!(
                    right,
                    None | Some(AboveRight)
                        | Some(BelowRight)
                        | Some(Vertical)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    down,
                    None | Some(BelowLeft)
                        | Some(BelowRight)
                        | Some(Horizontal)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    left,
                    Some(AboveRight) | Some(BelowRight) | Some(Horizontal) | Some(Damaged)
                ) && matches!(
                    up,
                    Some(BelowLeft) | Some(BelowRight) | Some(Vertical) | Some(Damaged)
                )
            }
            Horizontal => {
                matches!(
                    down,
                    None | Some(BelowLeft)
                        | Some(BelowRight)
                        | Some(Horizontal)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    up,
                    None | Some(AboveRight)
                        | Some(AboveLeft)
                        | Some(Horizontal)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    left,
                    Some(AboveRight) | Some(BelowRight) | Some(Horizontal) | Some(Damaged)
                ) && matches!(
                    right,
                    Some(AboveLeft) | Some(BelowLeft) | Some(Horizontal) | Some(Damaged)
                )
            }
            Vertical => {
                matches!(
                    right,
                    None | Some(AboveRight)
                        | Some(BelowRight)
                        | Some(Vertical)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    left,
                    None | Some(AboveLeft)
                        | Some(BelowLeft)
                        | Some(Vertical)
                        | Some(Obstruction)
                        | Some(Damaged)
                ) && matches!(
                    up,
                    Some(BelowLeft) | Some(BelowRight) | Some(Vertical) | Some(Damaged)
                ) && matches!(
                    down,
                    Some(AboveRight) | Some(AboveLeft) | Some(Vertical) | Some(Damaged)
                )
            }
            _ => unreachable!("only setable tiles"),
        }
    }
}
