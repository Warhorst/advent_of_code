use pad::{board::Board, direction::Direction};
use proc_macros::tile;

use crate::PuzzleInput;

pub fn solve_a(input: PuzzleInput) -> usize {
    if !input.is_example {
        return 0;
    }

    // TODO the strategy is: Use the board as a cellular automata, and collapse
    // tiles where possible. Repeat until no more changes occur

    let mut board = Board::<Tile>::from(input.text);

    loop {
        let mut new_board = board.clone();

        board
            .tiles_and_positions()
            .filter(|(t, _)| **t == Tile::Damaged)
            .for_each(|(_, pos)| {
                // todo fix: YP gows down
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

                let setable_tiles = Tile::setable_tiles()
                    .into_iter()
                    .filter(|t| Tile::tile_setable(*t, left, right, up, down))
                    .collect::<Vec<_>>();

                println!("Setable tiles at position {pos:?}: {setable_tiles:?}");

                // Allmost. I think I need to look for non damaged neighbours and based on the directions
                // I can go, chose a tile. It currently does not work because the open direction logic allows damaged tiles
                
                if setable_tiles.len() == 1 {
                    new_board.set_tile(pos, setable_tiles[0]).unwrap();
                }
            });

        board.print();

        if board == new_board {
            break;
        } else {
            board = new_board
        }
    }

    0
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

    fn tile_setable(
        corner: Tile,
        left: Option<Tile>,
        right: Option<Tile>,
        up: Option<Tile>,
        down: Option<Tile>,
    ) -> bool {
        match corner {
            // top left
            Tile::BelowRight => {
                Self::open_in_direction(right, Direction::XP)
                    && Self::open_in_direction(down, Direction::YP)
                    && Self::closed_in_direction(left, Direction::XM)
                    && Self::closed_in_direction(up, Direction::YM)
            }
            // top right
            Tile::BelowLeft => {
                Self::open_in_direction(left, Direction::XM)
                    && Self::open_in_direction(down, Direction::YP)
                    && Self::closed_in_direction(right, Direction::XP)
                    && Self::closed_in_direction(up, Direction::YM)
            }
            // bottom left
            Tile::AboveRight => {
                Self::open_in_direction(right, Direction::XP)
                    && Self::open_in_direction(up, Direction::YM)
                    && Self::closed_in_direction(left, Direction::XM)
                    && Self::closed_in_direction(down, Direction::YP)
            }
            // bottom right
            Tile::AboveLeft => {
                Self::open_in_direction(left, Direction::XM)
                    && Self::open_in_direction(up, Direction::YM)
                    && Self::closed_in_direction(right, Direction::XP)
                    && Self::closed_in_direction(down, Direction::YP)
            }
            Tile::Horizontal => {
                Self::open_in_direction(left, Direction::XM)
                    && Self::open_in_direction(right, Direction::XP)
                    && Self::closed_in_direction(up, Direction::YM)
                    && Self::closed_in_direction(down, Direction::YP)
            }
            Tile::Vertical => {
                Self::open_in_direction(up, Direction::YM)
                    && Self::open_in_direction(down, Direction::YP)
                    && Self::closed_in_direction(left, Direction::XM)
                    && Self::closed_in_direction(right, Direction::XP)
            }
            _ => unreachable!("only setable tiles"),
        }
    }

    fn open_in_direction(
        tile_opt: Option<Tile>,
        dir: Direction,
    ) -> bool {
        let tile = match tile_opt {
            Some(t) => t,
            None => return false,
        };

        if tile == Tile::Damaged {
            return true;
        }

        match dir {
            // Coming from left
            Direction::XP => matches!(tile, Tile::AboveLeft | Tile::BelowLeft | Tile::Horizontal),
            // Coming from right
            Direction::XM => matches!(tile, Tile::AboveRight | Tile::BelowRight | Tile::Horizontal),
            // Coming from above
            Direction::YP => matches!(tile, Tile::AboveRight | Tile::AboveLeft | Tile::Vertical),
            // Coming from below
            Direction::YM => matches!(tile, Tile::BelowRight | Tile::BelowLeft | Tile::Vertical),
            _ => unreachable!("only cardinal neighbours"),
        }
    }

    fn closed_in_direction(
        tile_opt: Option<Tile>,
        dir: Direction,
    ) -> bool {
        let tile = match tile_opt {
            Some(t) => t,
            None => return true,
        };

        if tile == Tile::Obstruction {
            return true;
        }

        match dir {
            // Coming from left
            Direction::XP => matches!(tile, Tile::AboveRight | Tile::BelowRight | Tile::Vertical),
            // Coming from right
            Direction::XM => matches!(tile, Tile::AboveLeft | Tile::BelowLeft | Tile::Vertical),
            // Coming from above
            Direction::YP => matches!(tile, Tile::BelowRight | Tile::BelowLeft | Tile::Horizontal),
            // Coming from below
            Direction::YM => matches!(tile, Tile::AboveRight | Tile::AboveLeft | Tile::Horizontal),
            _ => unreachable!("only cardinal neighbours"),
        }
    }
}
