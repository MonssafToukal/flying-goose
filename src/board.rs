pub mod defs;
pub mod fen;
pub mod helpers;
pub mod history;
pub mod initialization;
pub mod piece_movement;
pub mod state;
pub mod types;
pub mod zobrist;

use crate::{
    board::types::Piece, types::BitBoard,
};
use history::GameHistory;
use state::GameState;
use types::{ByPiece, BySide, BySquare};
use zobrist::Zobrist;

#[derive(Debug, Clone)]
pub struct Board {
    pub bb_pieces: BySide<ByPiece<BitBoard>>,
    pub bb_sides: BySide<BitBoard>,
    pub piece_list: BySquare<Option<Piece>>,
    pub game_state: GameState,
    pub history: GameHistory,
    pub zobrist_hashmap: Zobrist,
}
