use pad::board::Board;
use proc_macros::tile;

pub fn solve_a(input: &str) -> usize {
    // TODO the strategy is:
    // 1. Fill all the corners until no more exist
    // 2. Connect with H/V lines were possible
    // 3. Done

    let board = Board::<Tile>::from(input);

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
