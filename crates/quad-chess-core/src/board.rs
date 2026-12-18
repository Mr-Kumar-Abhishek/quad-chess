//! 14×14 cross-shaped 160-square 4-player chess board geometry.

/// Grid dimension (`14 × 14` bounding box with four `3 × 3` corner cutouts).
pub const BOARD_DIM: usize = 14;
/// Total cells in the `14 × 14` backing array.
pub const GRID_SIZE: usize = BOARD_DIM * BOARD_DIM;
/// Number of playable squares (`196 - 4 * 9 = 160`).
pub const PLAYABLE_CELLS: usize = 160;

/// Linear square index (`0..196`).
pub type CellId = u8;

/// The four players seated around the cross-shaped board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Player {
    Red = 0,
    Blue = 1,
    Yellow = 2,
    Green = 3,
}

impl Player {
    pub const ALL: [Player; 4] = [Player::Red, Player::Blue, Player::Yellow, Player::Green];

    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Red),
            1 => Some(Self::Blue),
            2 => Some(Self::Yellow),
            3 => Some(Self::Green),
            _ => None,
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Red => Self::Blue,
            Self::Blue => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Red,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Blue => "Blue",
            Self::Yellow => "Yellow",
            Self::Green => "Green",
        }
    }

    /// Forward `(dr, dc)` unit vector for pawns of this player.
    #[must_use]
    pub const fn forward_delta(self) -> (i8, i8) {
        match self {
            Self::Red => (-1, 0),
            Self::Blue => (0, 1),
            Self::Yellow => (1, 0),
            Self::Green => (0, -1),
        }
    }
}

/// Standard chess piece kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PieceKind {
    Pawn = 1,
    Knight = 2,
    Bishop = 3,
    Rook = 4,
    Queen = 5,
    King = 6,
}

impl PieceKind {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::Pawn),
            2 => Some(Self::Knight),
            3 => Some(Self::Bishop),
            4 => Some(Self::Rook),
            5 => Some(Self::Queen),
            6 => Some(Self::King),
            _ => None,
        }
    }
}

/// A chess piece owned by a [`Player`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub player: Player,
    pub kind: PieceKind,
}

impl Piece {
    #[must_use]
    pub const fn new(player: Player, kind: PieceKind) -> Self {
        Self { player, kind }
    }

    /// Packs into `(player << 4) | kind` for compact FFI transfer.
    #[must_use]
    pub const fn pack(self) -> u8 {
        ((self.player as u8) << 4) | (self.kind as u8)
    }
}

/// Board coordinate (`row ∈ 0..14`, `col ∈ 0..14`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coord {
    pub row: u8,
    pub col: u8,
}

/// Returns `true` if `(r, c)` lies on the 160-square cross-shaped board.
#[must_use]
pub const fn is_valid_square(r: i8, c: i8) -> bool {
    if r < 0 || r >= 14 || c < 0 || c >= 14 {
        return false;
    }
    let in_top_or_bot = r < 3 || r >= 11;
    let in_left_or_right = c < 3 || c >= 11;
    !(in_top_or_bot && in_left_or_right)
}

/// Converts `(row, col)` to a linear [`CellId`] (`0..196`).
#[must_use]
pub const fn cell_id(row: u8, col: u8) -> CellId {
    row * 14 + col
}

/// Converts a linear [`CellId`] (`0..196`) to [`Coord`].
#[must_use]
pub const fn coord_of(id: CellId) -> Coord {
    Coord {
        row: id / 14,
        col: id % 14,
    }
}

/// Steps from `id` by `(dr, dc)` if the destination is a valid playable square.
#[must_use]
pub const fn step_delta(id: CellId, dr: i8, dc: i8) -> Option<CellId> {
    let c = coord_of(id);
    let nr = c.row as i8 + dr;
    let nc = c.col as i8 + dc;
    if is_valid_square(nr, nc) {
        Some(cell_id(nr as u8, nc as u8))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_board_has_exactly_160_playable_squares() {
        let mut count = 0usize;
        for r in 0..14i8 {
            for c in 0..14i8 {
                if is_valid_square(r, c) {
                    count += 1;
                }
            }
        }
        assert_eq!(count, PLAYABLE_CELLS);
    }

    #[test]
    fn player_cycle_rotates_clockwise_across_four_players() {
        assert_eq!(Player::Red.next(), Player::Blue);
        assert_eq!(Player::Blue.next(), Player::Yellow);
        assert_eq!(Player::Yellow.next(), Player::Green);
        assert_eq!(Player::Green.next(), Player::Red);
    }
}
