//! English draughts (American checkers) on 8x8: mandatory capture, multi-jumps, kings.
//!
//! Rules followed (public, standard rules; see `docs/GAMES.md`): men move and capture one step
//! diagonally forward; kings in all four diagonal directions; capturing is compulsory and a jump
//! sequence must be completed; a man that reaches the far row is crowned and its move ends; a
//! player with no legal move loses. Only for playouts (so that random games terminate) a game is
//! drawn after [`QUIET_LIMIT`] plies without a capture or a man move; this never affects perft
//! counts at the depths used in tests.

use crate::{Game, Outcome, Player};

/// Plies without capture or man move after which a playout is declared a draw.
pub const QUIET_LIMIT: u16 = 80;

const MAX_PATH: usize = 13;

/// A move: the squares visited, `sq[0]` is the origin. Squares are `row * 8 + col`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    len: u8,
    sq: [u8; MAX_PATH],
}

impl Move {
    fn new(path: &[u8]) -> Move {
        let mut sq = [0; MAX_PATH];
        sq[..path.len()].copy_from_slice(path);
        Move {
            len: path.len() as u8,
            sq,
        }
    }

    /// Visited squares, origin first.
    pub fn path(&self) -> &[u8] {
        &self.sq[..self.len as usize]
    }

    /// True when the move captures at least one piece.
    pub fn is_capture(&self) -> bool {
        let p = self.path();
        (p[0] as i8 / 8 - p[1] as i8 / 8).abs() == 2
    }

    /// Human-readable form such as `b6-a5` or `c3xe5xg7` (files a-h, ranks 1-8, rank 1 = row 0).
    pub fn notation(&self) -> String {
        let sep = if self.is_capture() { "x" } else { "-" };
        self.path()
            .iter()
            .map(|&s| format!("{}{}", (b'a' + s % 8) as char, s / 8 + 1))
            .collect::<Vec<_>>()
            .join(sep)
    }
}

/// Position. Positive = first player (moves up the board, starts on rows 0-2), negative = second.
/// Magnitude 1 = man, 2 = king.
#[derive(Clone, Debug)]
pub struct Draughts {
    board: [i8; 64],
    turn: Player,
    quiet: u16,
}

impl Default for Draughts {
    fn default() -> Self {
        Self::new()
    }
}

const DIRS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];

impl Draughts {
    pub fn new() -> Self {
        let mut board = [0i8; 64];
        for r in 0..8usize {
            for c in 0..8usize {
                if (r + c) % 2 == 0 {
                    // Dark squares: a1 (row 0, col 0) is dark, as on a standard board.
                    if r < 3 {
                        board[r * 8 + c] = 1;
                    } else if r > 4 {
                        board[r * 8 + c] = -1;
                    }
                }
            }
        }
        Draughts {
            board,
            turn: Player::First,
            quiet: 0,
        }
    }

    /// Side to move.
    pub fn to_move(&self) -> Player {
        self.turn
    }

    /// Piece counts `(first men, first kings, second men, second kings)`.
    pub fn material(&self) -> (u32, u32, u32, u32) {
        let n = |v: i8| self.board.iter().filter(|&&x| x == v).count() as u32;
        (n(1), n(2), n(-1), n(-2))
    }

    fn sign(p: Player) -> i8 {
        match p {
            Player::First => 1,
            Player::Second => -1,
        }
    }

    fn crown_row(p: Player) -> i8 {
        match p {
            Player::First => 7,
            Player::Second => 0,
        }
    }

    fn jumps(
        &self,
        board: &[i8; 64],
        at: i8,
        piece: i8,
        taken: u64,
        path: &mut Vec<u8>,
        out: &mut Vec<Move>,
    ) {
        let sgn = piece.signum();
        let king = piece.abs() == 2;
        let mut extended = false;
        for &(dr, dc) in &DIRS {
            if !king && dr != sgn {
                continue;
            }
            let (r, c) = (at / 8 + dr, at % 8 + dc);
            let (lr, lc) = (r + dr, c + dc);
            if !(0..8).contains(&lr) || !(0..8).contains(&lc) {
                continue;
            }
            let mid = (r * 8 + c) as usize;
            let land = (lr * 8 + lc) as usize;
            if board[mid] * sgn >= 0 || taken & (1 << mid) != 0 || board[land] != 0 {
                continue;
            }
            extended = true;
            path.push(land as u8);
            let crowned = !king && lr == Self::crown_row(self.side_of(sgn));
            if crowned {
                out.push(Move::new(path));
            } else {
                self.jumps(board, land as i8, piece, taken | (1 << mid), path, out);
            }
            path.pop();
        }
        if !extended && path.len() > 1 {
            out.push(Move::new(path));
        }
    }

    fn side_of(&self, sgn: i8) -> Player {
        if sgn > 0 {
            Player::First
        } else {
            Player::Second
        }
    }
}

impl Game for Draughts {
    type Move = Move;

    fn moves(&self) -> Vec<Move> {
        if self.outcome_by_rule().is_some() {
            return Vec::new();
        }
        self.legal_moves()
    }

    fn apply(&mut self, m: Move) {
        let p = m.path();
        let piece = self.board[p[0] as usize];
        self.board[p[0] as usize] = 0;
        for w in p.windows(2) {
            let (a, b) = (w[0] as i8, w[1] as i8);
            if (a / 8 - b / 8).abs() == 2 {
                self.board[((a + b) / 2) as usize] = 0; // jumped piece
            }
        }
        let end = *p.last().unwrap() as i8;
        let crowned = piece.abs() == 1 && end / 8 == Self::crown_row(self.turn);
        self.board[end as usize] = if crowned { piece * 2 } else { piece };
        if m.is_capture() || piece.abs() == 1 {
            self.quiet = 0;
        } else {
            self.quiet += 1;
        }
        self.turn = self.turn.other();
    }

    fn outcome(&self) -> Option<Outcome> {
        if let Some(o) = self.outcome_by_rule() {
            return Some(o);
        }
        if self.legal_moves().is_empty() {
            return Some(Outcome::Win(self.turn.other()));
        }
        None
    }
}

impl Draughts {
    fn outcome_by_rule(&self) -> Option<Outcome> {
        (self.quiet >= QUIET_LIMIT).then_some(Outcome::Draw)
    }

    fn legal_moves(&self) -> Vec<Move> {
        let sgn = Self::sign(self.turn);
        let mut caps = Vec::new();
        for s in 0..64usize {
            let piece = self.board[s];
            if piece * sgn > 0 {
                let mut b = self.board;
                b[s] = 0; // the moving piece leaves its origin square
                let mut path = vec![s as u8];
                self.jumps(&b, s as i8, piece, 0, &mut path, &mut caps);
            }
        }
        if !caps.is_empty() {
            return caps;
        }
        let mut out = Vec::new();
        for s in 0..64usize {
            let piece = self.board[s];
            if piece * sgn <= 0 {
                continue;
            }
            for &(dr, dc) in &DIRS {
                if piece.abs() == 1 && dr != sgn {
                    continue;
                }
                let (r, c) = (s as i8 / 8 + dr, s as i8 % 8 + dc);
                if (0..8).contains(&r)
                    && (0..8).contains(&c)
                    && self.board[(r * 8 + c) as usize] == 0
                {
                    out.push(Move::new(&[s as u8, (r * 8 + c) as u8]));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{perft, play_random};

    #[test]
    fn perft_matches_published_values() {
        // Published English-draughts perft numbers (one multi-jump = one move).
        let want = [1, 7, 49, 302, 1469, 7361, 36768, 179_740];
        let g = Draughts::new();
        for (d, &w) in want.iter().enumerate() {
            assert_eq!(perft(&g, d as u32), w, "depth {d}");
        }
    }

    #[test]
    #[ignore = "slow in debug builds: cargo test --release -- --ignored"]
    fn perft_deep() {
        let g = Draughts::new();
        assert_eq!(perft(&g, 8), 845_931);
        assert_eq!(perft(&g, 9), 3_963_680);
    }

    #[test]
    fn opening_has_seven_moves() {
        let g = Draughts::new();
        let mut n: Vec<String> = g.moves().iter().map(Move::notation).collect();
        n.sort();
        assert_eq!(
            n,
            [
                "a3-b4", "c3-b4", "c3-d4", "e3-d4", "e3-f4", "g3-f4", "g3-h4"
            ]
        );
        assert_eq!(g.material(), (12, 0, 12, 0));
    }

    fn custom(pieces: &[(usize, i8)], turn: Player) -> Draughts {
        let mut board = [0i8; 64];
        for &(s, p) in pieces {
            board[s] = p;
        }
        Draughts {
            board,
            turn,
            quiet: 0,
        }
    }

    #[test]
    fn capture_is_mandatory() {
        // Man on c3 (square 18) must jump the enemy man on d4 (27) to e5 (36);
        // the man on a1 (0) could step but must not.
        let g = custom(&[(18, 1), (27, -1), (0, 1)], Player::First);
        let m = g.moves();
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].notation(), "c3xe5");
    }

    #[test]
    fn multi_jump_is_one_move_and_crowns() {
        // Man on a3 (16) jumps b4 (25) to c5 (34), then d6 (43) to e7 (52): a two-jump chain
        // is a single move; e7 is not the crown row so the man stays a man.
        let g = custom(&[(16, 1), (25, -1), (43, -1)], Player::First);
        let m = g.moves();
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].notation(), "a3xc5xe7");
        let mut h = g.clone();
        h.apply(m[0]);
        assert_eq!(h.material(), (1, 0, 0, 0));
        // Landing on the crown row ends the move and crowns.
        let g = custom(&[(41, 1), (50, -1), (52, -1)], Player::First);
        let m = g.moves();
        assert_eq!(m.len(), 1);
        let mut h = g.clone();
        h.apply(m[0]);
        assert_eq!(
            h.material(),
            (0, 1, 1, 0),
            "crowned man stops, one enemy man remains"
        );
    }

    #[test]
    fn king_moves_backwards_and_man_does_not() {
        let king = custom(&[(27, 2), (63, -1)], Player::First);
        assert_eq!(king.moves().len(), 4);
        let man = custom(&[(27, 1), (63, -1)], Player::First);
        assert_eq!(man.moves().len(), 2);
    }

    #[test]
    fn no_moves_means_loss() {
        let g = custom(&[(0, 1), (9, 1), (63, -1)], Player::Second);
        // The lone second-player man on h8 (63) can still move; blocking it with men on g7 and f6
        // (and no capture available) leaves the side to move without a legal move.
        assert_eq!(g.outcome(), None);
        let blocked = custom(&[(63, -1), (54, 1), (45, 1)], Player::Second);
        assert_eq!(blocked.outcome(), Some(Outcome::Win(Player::First)));
    }

    #[test]
    fn random_playouts_terminate() {
        for seed in 1..=20 {
            let (end, line) = play_random(Draughts::new(), seed, 2000);
            assert!(end.outcome().is_some(), "seed {seed} did not finish");
            assert!(!line.is_empty());
        }
    }
}
