#![cfg_attr(not(test), no_std)]

pub mod board;
pub mod engine;

pub use board::{
    BOARD_DIM, CellId, Coord, GRID_SIZE, PLAYABLE_CELLS, Piece, PieceKind, Player, cell_id,
    coord_of, is_valid_square, step_delta,
};
pub use engine::{GameState, Move};
