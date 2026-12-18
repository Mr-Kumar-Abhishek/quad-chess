//! 4-player 160-square chess rules, legal move generation, check/checkmate, and move history.

use crate::board::{
    CellId, GRID_SIZE, Piece, PieceKind, Player, cell_id, coord_of, is_valid_square, step_delta,
};

/// Maximum number of half-moves recorded in `GameState`.
pub const MAX_MOVES: usize = 256;

/// A single move from `from` square to `to` square.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Move {
    pub from: CellId,
    pub to: CellId,
}

/// Complete 4-player chess game state (zero heap allocation).
#[derive(Debug, Clone)]
pub struct GameState {
    pub cells: [Option<Piece>; GRID_SIZE],
    pub turn: Player,
    pub eliminated: [bool; 4],
    pub in_check: [bool; 4],
    pub winner: Option<Player>,
    pub move_history: [Move; MAX_MOVES],
    pub move_count: usize,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    /// Creates a new standard 4-player chess starting position (64 pieces).
    #[must_use]
    pub const fn new() -> Self {
        let mut cells = [None; GRID_SIZE];
        let back_rank = [
            PieceKind::Rook,
            PieceKind::Knight,
            PieceKind::Bishop,
            PieceKind::Queen,
            PieceKind::King,
            PieceKind::Bishop,
            PieceKind::Knight,
            PieceKind::Rook,
        ];

        let mut i = 0u8;
        while i < 8 {
            let k = back_rank[i as usize];
            // Red (South): r=13, pawns r=12, c=3..=10
            cells[cell_id(13, 3 + i) as usize] = Some(Piece::new(Player::Red, k));
            cells[cell_id(12, 3 + i) as usize] = Some(Piece::new(Player::Red, PieceKind::Pawn));

            // Yellow (North): r=0, pawns r=1, c=3..=10
            cells[cell_id(0, 3 + i) as usize] = Some(Piece::new(Player::Yellow, k));
            cells[cell_id(1, 3 + i) as usize] = Some(Piece::new(Player::Yellow, PieceKind::Pawn));

            // Blue (West): c=0, pawns c=1, r=3..=10
            cells[cell_id(3 + i, 0) as usize] = Some(Piece::new(Player::Blue, k));
            cells[cell_id(3 + i, 1) as usize] = Some(Piece::new(Player::Blue, PieceKind::Pawn));

            // Green (East): c=13, pawns c=12, r=3..=10
            cells[cell_id(3 + i, 13) as usize] = Some(Piece::new(Player::Green, k));
            cells[cell_id(3 + i, 12) as usize] = Some(Piece::new(Player::Green, PieceKind::Pawn));
            i += 1;
        }

        Self {
            cells,
            turn: Player::Red,
            eliminated: [false; 4],
            in_check: [false; 4],
            winner: None,
            move_history: [Move { from: 0, to: 0 }; MAX_MOVES],
            move_count: 0,
        }
    }

    /// Generates all legal destination squares from `from` for the current `turn` player.
    pub fn legal_moves_from(&self, from: CellId, out: &mut [CellId; GRID_SIZE]) -> usize {
        if self.winner.is_some() || from as usize >= GRID_SIZE {
            return 0;
        }
        let Some(piece) = self.cells[from as usize] else {
            return 0;
        };
        if piece.player != self.turn || self.eliminated[piece.player as usize] {
            return 0;
        }

        let mut pseudo = [0u8; GRID_SIZE];
        let pseudo_count = self.pseudo_moves_from(from, piece, &mut pseudo);
        let mut legal_count = 0usize;
        for &to in &pseudo[..pseudo_count] {
            if !self.leaves_king_in_check(from, to, piece.player)
                && !out[..legal_count].contains(&to)
            {
                out[legal_count] = to;
                legal_count += 1;
            }
        }
        legal_count
    }

    /// Attempts to play a legal move `from -> to`. Returns `true` if applied.
    pub fn make_move(&mut self, from: CellId, to: CellId) -> bool {
        if self.winner.is_some() {
            return false;
        }
        let mut legal = [0u8; GRID_SIZE];
        let count = self.legal_moves_from(from, &mut legal);
        if !legal[..count].contains(&to) {
            return false;
        }

        self.apply_raw_move(from, to);
        if self.move_count < MAX_MOVES {
            self.move_history[self.move_count] = Move { from, to };
            self.move_count += 1;
        }
        self.advance_turn_and_check_status();
        true
    }

    fn apply_raw_move(&mut self, from: CellId, to: CellId) {
        let Some(mut piece) = self.cells[from as usize].take() else {
            return;
        };
        if piece.kind == PieceKind::Pawn {
            let (dr, dc) = piece.player.forward_delta();
            if step_delta(to, dr, dc).is_none() {
                piece.kind = PieceKind::Queen;
            }
        }
        if let Some(captured) = self.cells[to as usize]
            && captured.kind == PieceKind::King
        {
            self.eliminate_player(captured.player);
        }
        self.cells[to as usize] = Some(piece);
    }

    fn eliminate_player(&mut self, p: Player) {
        self.eliminated[p as usize] = true;
        self.in_check[p as usize] = false;
        for cell in &mut self.cells {
            if let Some(piece) = cell
                && piece.player == p
            {
                *cell = None;
            }
        }
    }

    fn advance_turn_and_check_status(&mut self) {
        for p in Player::ALL {
            if !self.eliminated[p as usize] {
                self.in_check[p as usize] = self.is_king_in_check(p);
            }
        }

        for _ in 0..4 {
            self.turn = self.turn.next();
            let cur = self.turn;
            if self.eliminated[cur as usize] {
                continue;
            }
            if !self.player_has_any_legal_move(cur) && self.in_check[cur as usize] {
                self.eliminate_player(cur);
                continue;
            }
            break;
        }

        let mut alive = 0u8;
        let mut last_alive = None;
        for p in Player::ALL {
            if !self.eliminated[p as usize] {
                alive += 1;
                last_alive = Some(p);
            }
        }
        if alive == 1 {
            self.winner = last_alive;
        }
    }

    fn player_has_any_legal_move(&self, p: Player) -> bool {
        let mut out = [0u8; GRID_SIZE];
        for idx in 0..GRID_SIZE {
            if let Some(piece) = self.cells[idx]
                && piece.player == p
            {
                let mut clone = self.clone();
                clone.turn = p;
                if clone.legal_moves_from(idx as u8, &mut out) > 0 {
                    return true;
                }
            }
        }
        false
    }

    fn leaves_king_in_check(&self, from: CellId, to: CellId, p: Player) -> bool {
        let mut sim = self.clone();
        sim.apply_raw_move(from, to);
        sim.is_king_in_check(p)
    }

    /// Returns `true` if `player`'s King is attacked by any active opponent.
    #[must_use]
    pub fn is_king_in_check(&self, player: Player) -> bool {
        let Some(king_pos) = self.find_king(player) else {
            return false;
        };
        let mut buf = [0u8; GRID_SIZE];
        for idx in 0..GRID_SIZE {
            let Some(piece) = self.cells[idx] else {
                continue;
            };
            if piece.player == player || self.eliminated[piece.player as usize] {
                continue;
            }
            let n = self.pseudo_moves_from(idx as u8, piece, &mut buf);
            if buf[..n].contains(&king_pos) {
                return true;
            }
        }
        false
    }

    fn find_king(&self, player: Player) -> Option<CellId> {
        for (idx, cell) in self.cells.iter().enumerate() {
            if let Some(p) = cell
                && p.player == player
                && p.kind == PieceKind::King
            {
                return Some(idx as u8);
            }
        }
        None
    }

    fn pseudo_moves_from(
        &self,
        from: CellId,
        piece: Piece,
        out: &mut [CellId; GRID_SIZE],
    ) -> usize {
        let mut count = 0usize;
        match piece.kind {
            PieceKind::Pawn => {
                let (dr, dc) = piece.player.forward_delta();
                let c = coord_of(from);
                if let Some(step1) = step_delta(from, dr, dc)
                    && self.cells[step1 as usize].is_none()
                {
                    push_unique(out, &mut count, step1);
                    let on_start = match piece.player {
                        Player::Red => c.row == 12,
                        Player::Blue => c.col == 1,
                        Player::Yellow => c.row == 1,
                        Player::Green => c.col == 12,
                    };
                    if on_start
                        && let Some(step2) = step_delta(step1, dr, dc)
                        && self.cells[step2 as usize].is_none()
                    {
                        push_unique(out, &mut count, step2);
                    }
                }
                let cap_deltas = if dr != 0 {
                    [(dr, -1), (dr, 1)]
                } else {
                    [(-1, dc), (1, dc)]
                };
                for &(cdr, cdc) in &cap_deltas {
                    if let Some(cap) = step_delta(from, cdr, cdc)
                        && let Some(target) = self.cells[cap as usize]
                        && target.player != piece.player
                    {
                        push_unique(out, &mut count, cap);
                    }
                }
            }
            PieceKind::Knight => {
                const JUMPS: [(i8, i8); 8] = [
                    (-2, -1),
                    (-2, 1),
                    (-1, -2),
                    (-1, 2),
                    (1, -2),
                    (1, 2),
                    (2, -1),
                    (2, 1),
                ];
                for &(dr, dc) in &JUMPS {
                    if let Some(dest) = step_delta(from, dr, dc)
                        && self.cells[dest as usize].is_none_or(|t| t.player != piece.player)
                    {
                        push_unique(out, &mut count, dest);
                    }
                }
            }
            PieceKind::Bishop => {
                self.collect_rays(from, piece.player, &[(1, 1), (1, -1), (-1, 1), (-1, -1)], out, &mut count);
            }
            PieceKind::Rook => {
                self.collect_rays(from, piece.player, &[(1, 0), (-1, 0), (0, 1), (0, -1)], out, &mut count);
            }
            PieceKind::Queen => {
                self.collect_rays(
                    from,
                    piece.player,
                    &[(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)],
                    out,
                    &mut count,
                );
            }
            PieceKind::King => {
                for &(dr, dc) in &[
                    (1, 0),
                    (-1, 0),
                    (0, 1),
                    (0, -1),
                    (1, 1),
                    (1, -1),
                    (-1, 1),
                    (-1, -1),
                ] {
                    if let Some(dest) = step_delta(from, dr, dc)
                        && self.cells[dest as usize].is_none_or(|t| t.player != piece.player)
                    {
                        push_unique(out, &mut count, dest);
                    }
                }
            }
        }
        count
    }

    fn collect_rays(
        &self,
        from: CellId,
        owner: Player,
        dirs: &[(i8, i8)],
        out: &mut [CellId; GRID_SIZE],
        count: &mut usize,
    ) {
        let origin = coord_of(from);
        for &(dr, dc) in dirs {
            let mut r = origin.row as i8 + dr;
            let mut c = origin.col as i8 + dc;
            while is_valid_square(r, c) {
                let next = cell_id(r as u8, c as u8);
                match self.cells[next as usize] {
                    None => {
                        push_unique(out, count, next);
                        r += dr;
                        c += dc;
                    }
                    Some(t) => {
                        if t.player != owner {
                            push_unique(out, count, next);
                        }
                        break;
                    }
                }
            }
        }
    }
}

fn push_unique(out: &mut [CellId; GRID_SIZE], count: &mut usize, cell: CellId) {
    if *count < GRID_SIZE && !out[..*count].contains(&cell) {
        out[*count] = cell;
        *count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn four_kings_board() -> GameState {
        let mut g = GameState::new();
        g.cells = [None; GRID_SIZE];
        g.cells[cell_id(13, 7) as usize] = Some(Piece::new(Player::Red, PieceKind::King));
        g.cells[cell_id(7, 0) as usize] = Some(Piece::new(Player::Blue, PieceKind::King));
        g.cells[cell_id(0, 7) as usize] = Some(Piece::new(Player::Yellow, PieceKind::King));
        g.cells[cell_id(7, 13) as usize] = Some(Piece::new(Player::Green, PieceKind::King));
        g
    }

    #[test]
    fn initial_board_has_64_pieces_and_red_starts() {
        let g = GameState::new();
        assert_eq!(g.turn, Player::Red);
        assert_eq!(g.cells.iter().filter(|c| c.is_some()).count(), 64);
    }

    #[test]
    fn four_player_opening_turn_rotation() {
        let mut g = GameState::new();
        assert!(g.make_move(cell_id(12, 7), cell_id(10, 7)));
        assert_eq!(g.turn, Player::Blue);
        assert!(g.make_move(cell_id(7, 1), cell_id(7, 3)));
        assert_eq!(g.turn, Player::Yellow);
        assert!(g.make_move(cell_id(1, 7), cell_id(3, 7)));
        assert_eq!(g.turn, Player::Green);
        assert!(g.make_move(cell_id(7, 12), cell_id(7, 10)));
        assert_eq!(g.turn, Player::Red);
        assert_eq!(g.move_count, 4);
    }

    #[test]
    fn rook_check_across_center_and_block_resolution() {
        let mut g = four_kings_board();
        g.turn = Player::Yellow;
        g.cells[cell_id(13, 3) as usize] = Some(Piece::new(Player::Red, PieceKind::Rook));
        g.cells[cell_id(3, 7) as usize] = Some(Piece::new(Player::Yellow, PieceKind::Rook));
        // Yellow Rook at (3,7) moves to (10,7) checking Red King at (13,7)? Turn is Yellow -> Green -> Red; test direct check:
        g.cells[cell_id(10, 7) as usize] = Some(Piece::new(Player::Yellow, PieceKind::Rook));
        assert!(g.is_king_in_check(Player::Red));
        g.turn = Player::Red;
        // Unrelated move illegal
        assert!(!g.make_move(cell_id(13, 3), cell_id(12, 3)));
        // Red King evades
        assert!(g.make_move(cell_id(13, 7), cell_id(13, 6)));
        assert!(!g.is_king_in_check(Player::Red));
    }

    #[test]
    fn knight_check_must_be_captured_or_evaded() {
        let mut g = four_kings_board();
        g.turn = Player::Red;
        g.cells[cell_id(13, 3) as usize] = Some(Piece::new(Player::Red, PieceKind::Rook));
        g.cells[cell_id(11, 6) as usize] = Some(Piece::new(Player::Blue, PieceKind::Knight));
        assert!(g.is_king_in_check(Player::Red));
        assert!(!g.make_move(cell_id(13, 3), cell_id(12, 3)));
        assert!(g.make_move(cell_id(13, 7), cell_id(13, 8)));
        assert!(!g.is_king_in_check(Player::Red));
    }

    #[test]
    fn bishop_and_queen_diagonal_checks() {
        let mut g = four_kings_board();
        g.cells[cell_id(10, 4) as usize] = Some(Piece::new(Player::Blue, PieceKind::Bishop));
        assert!(g.is_king_in_check(Player::Red));

        g.cells[cell_id(10, 4) as usize] = None;
        g.cells[cell_id(4, 3) as usize] = Some(Piece::new(Player::Green, PieceKind::Queen));
        assert!(g.is_king_in_check(Player::Yellow));
    }

    #[test]
    fn pawn_diagonal_check_and_promotion_check() {
        let mut g = four_kings_board();
        g.turn = Player::Red;
        // Blue pawn at (12, 6) attacks (13, 7) diagonally? Blue moves dc=+1, so (12, 6) -> (13, 7)!
        g.cells[cell_id(12, 6) as usize] = Some(Piece::new(Player::Blue, PieceKind::Pawn));
        assert!(g.is_king_in_check(Player::Red));

        // Red pawn at (1, 4) advances to (0, 4), auto-promotes to Queen, and checks Yellow King at (0, 7).
        g.cells[cell_id(12, 6) as usize] = None;
        g.cells[cell_id(1, 4) as usize] = Some(Piece::new(Player::Red, PieceKind::Pawn));
        assert!(g.make_move(cell_id(1, 4), cell_id(0, 4)));
        assert_eq!(
            g.cells[cell_id(0, 4) as usize],
            Some(Piece::new(Player::Red, PieceKind::Queen))
        );
        assert!(g.in_check[Player::Yellow as usize]);
    }

    #[test]
    fn absolute_pin_prevents_exposing_own_king() {
        let mut g = four_kings_board();
        g.turn = Player::Red;
        g.cells[cell_id(12, 7) as usize] = Some(Piece::new(Player::Red, PieceKind::Rook));
        g.cells[cell_id(8, 7) as usize] = Some(Piece::new(Player::Yellow, PieceKind::Rook));
        assert!(!g.make_move(cell_id(12, 7), cell_id(12, 8)));
        assert!(g.make_move(cell_id(12, 7), cell_id(8, 7)));
    }

    #[test]
    fn discovered_check_sets_opponent_in_check() {
        let mut g = four_kings_board();
        g.turn = Player::Red;
        g.cells[cell_id(8, 7) as usize] = Some(Piece::new(Player::Red, PieceKind::Rook));
        g.cells[cell_id(5, 7) as usize] = Some(Piece::new(Player::Red, PieceKind::Knight));
        assert!(!g.is_king_in_check(Player::Yellow));
        assert!(g.make_move(cell_id(5, 7), cell_id(4, 5)));
        assert!(g.in_check[Player::Yellow as usize]);
    }

    #[test]
    fn double_check_requires_king_move_only() {
        let mut g = four_kings_board();
        g.turn = Player::Red;
        g.cells[cell_id(12, 3) as usize] = Some(Piece::new(Player::Red, PieceKind::Rook));
        g.cells[cell_id(9, 7) as usize] = Some(Piece::new(Player::Yellow, PieceKind::Rook));
        g.cells[cell_id(11, 6) as usize] = Some(Piece::new(Player::Blue, PieceKind::Knight));
        // Blocking Yellow Rook at (12, 7) fails because Blue Knight still checks.
        assert!(!g.make_move(cell_id(12, 3), cell_id(12, 7)));
        assert!(g.make_move(cell_id(13, 7), cell_id(13, 8)));
    }

    #[test]
    fn three_way_simultaneous_check_against_one_king() {
        let mut g = four_kings_board();
        g.turn = Player::Red;
        // Blue Rook (13, 3), Yellow Rook (9, 7), and Green Bishop (11, 9) all attack Red King (13, 7).
        g.cells[cell_id(13, 3) as usize] = Some(Piece::new(Player::Blue, PieceKind::Rook));
        g.cells[cell_id(9, 7) as usize] = Some(Piece::new(Player::Yellow, PieceKind::Rook));
        g.cells[cell_id(11, 9) as usize] = Some(Piece::new(Player::Green, PieceKind::Bishop));
        assert!(g.is_king_in_check(Player::Red));
        assert!(!g.make_move(cell_id(13, 7), cell_id(13, 6)));
        assert!(!g.make_move(cell_id(13, 7), cell_id(12, 7)));
        assert!(g.make_move(cell_id(13, 7), cell_id(12, 6)));
    }

    #[test]
    fn king_cannot_step_adjacent_to_enemy_king() {
        let mut g = four_kings_board();
        g.turn = Player::Red;
        g.cells[cell_id(13, 7) as usize] = None;
        g.cells[cell_id(2, 7) as usize] = Some(Piece::new(Player::Red, PieceKind::King));
        assert!(!g.make_move(cell_id(2, 7), cell_id(1, 7)));
        assert!(g.make_move(cell_id(2, 7), cell_id(3, 7)));
    }

    #[test]
    fn four_player_checkmate_eliminates_one_and_continues_with_three() {
        let mut g = four_kings_board();
        g.turn = Player::Red;
        // Blue King at (7, 0) cornered at (3, 0): Red Queen at (4, 1) defended by Red Rook at (4, 5) mates Blue.
        g.cells[cell_id(7, 0) as usize] = None;
        g.cells[cell_id(3, 0) as usize] = Some(Piece::new(Player::Blue, PieceKind::King));
        g.cells[cell_id(4, 5) as usize] = Some(Piece::new(Player::Red, PieceKind::Rook));
        g.cells[cell_id(4, 2) as usize] = Some(Piece::new(Player::Red, PieceKind::Queen));
        assert!(g.make_move(cell_id(4, 2), cell_id(4, 1)));
        assert!(g.eliminated[Player::Blue as usize]);
        assert!(g.winner.is_none());
        assert_eq!(g.turn, Player::Yellow);
    }

    #[test]
    fn final_checkmate_declares_last_standing_winner() {
        let mut g = four_kings_board();
        g.eliminated[Player::Blue as usize] = true;
        g.eliminated[Player::Green as usize] = true;
        g.cells[cell_id(7, 0) as usize] = None;
        g.cells[cell_id(7, 13) as usize] = None;
        g.turn = Player::Red;
        g.cells[cell_id(0, 7) as usize] = None;
        g.cells[cell_id(0, 3) as usize] = Some(Piece::new(Player::Yellow, PieceKind::King));
        g.cells[cell_id(2, 4) as usize] = Some(Piece::new(Player::Red, PieceKind::Rook));
        g.cells[cell_id(1, 5) as usize] = Some(Piece::new(Player::Red, PieceKind::Queen));
        assert!(g.make_move(cell_id(1, 5), cell_id(1, 4)));
        assert!(g.eliminated[Player::Yellow as usize]);
        assert_eq!(g.winner, Some(Player::Red));
    }

    #[test]
    fn non_check_no_legal_moves_does_not_eliminate_king() {
        let mut g = four_kings_board();
        g.eliminated[Player::Yellow as usize] = true;
        g.eliminated[Player::Green as usize] = true;
        g.turn = Player::Red;
        // Blue King at (3, 0) surrounded on (3, 1), (4, 0), (4, 1) without being in check.
        g.cells[cell_id(7, 0) as usize] = None;
        g.cells[cell_id(3, 0) as usize] = Some(Piece::new(Player::Blue, PieceKind::King));
        g.cells[cell_id(5, 1) as usize] = Some(Piece::new(Player::Red, PieceKind::Rook));
        g.cells[cell_id(4, 2) as usize] = Some(Piece::new(Player::Red, PieceKind::Rook));
        assert!(g.make_move(cell_id(4, 2), cell_id(4, 3)));
        assert!(!g.eliminated[Player::Blue as usize]);
        assert!(g.winner.is_none());
    }
}
