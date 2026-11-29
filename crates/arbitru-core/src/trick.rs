//! "Mini-trick": a complete, perfect-information card game used as the second reference rule set.
//!
//! Two players each hold five cards (ranks 1..=10, no suits). The leader plays a card, the other
//! player answers, the higher rank wins the trick and leads next. After five tricks the player with
//! more tricks wins; 3-2 or better always decides, there are no draws with five tricks.
//! Hands are fixed by the constructor (no shuffling, no hidden information: that is a later issue).

use crate::{Game, Outcome, Player};

/// Number of cards per hand (and number of tricks).
pub const HAND: usize = 5;

/// A card rank, `1..=10`.
pub type Card = u8;

#[derive(Clone, Debug)]
pub struct MiniTrick {
    /// Cards still in hand, as bit `1 << rank` (index 0 = first player).
    hands: [u16; 2],
    /// Card the leader has put on the table, if the trick is half played.
    lead: Option<Card>,
    leader: Player,
    tricks: [u8; 2],
}

fn idx(p: Player) -> usize {
    match p {
        Player::First => 0,
        Player::Second => 1,
    }
}

fn mask(cards: &[Card; HAND]) -> u16 {
    cards.iter().fold(0, |m, &c| m | (1 << c))
}

impl MiniTrick {
    /// Deal the given hands. Ranks must be distinct and in `1..=10`.
    pub fn new(first: [Card; HAND], second: [Card; HAND]) -> Result<Self, String> {
        let (a, b) = (mask(&first), mask(&second));
        if a.count_ones() as usize != HAND || b.count_ones() as usize != HAND || a & b != 0 {
            return Err("hands must contain five distinct cards, none shared".into());
        }
        if first.iter().chain(&second).any(|&c| !(1..=10).contains(&c)) {
            return Err("ranks must be in 1..=10".into());
        }
        Ok(MiniTrick {
            hands: [a, b],
            lead: None,
            leader: Player::First,
            tricks: [0, 0],
        })
    }

    /// Fixed demo deal: odd ranks against even ranks.
    pub fn demo() -> Self {
        Self::new([1, 3, 5, 7, 9], [2, 4, 6, 8, 10]).expect("valid demo deal")
    }

    /// Player who must play the next card.
    pub fn to_move(&self) -> Player {
        if self.lead.is_some() {
            self.leader.other()
        } else {
            self.leader
        }
    }

    /// Tricks won so far by `(first, second)`.
    pub fn tricks(&self) -> (u8, u8) {
        (self.tricks[0], self.tricks[1])
    }
}

impl Game for MiniTrick {
    type Move = Card;

    fn moves(&self) -> Vec<Card> {
        if self.outcome().is_some() {
            return Vec::new();
        }
        let h = self.hands[idx(self.to_move())];
        (1..=10u8).filter(|&c| h & (1 << c) != 0).collect()
    }

    fn apply(&mut self, c: Card) {
        let who = self.to_move();
        self.hands[idx(who)] &= !(1 << c);
        match self.lead.take() {
            None => self.lead = Some(c),
            Some(l) => {
                // Ranks are distinct, so there is always exactly one winner.
                let leader_wins = l > c;
                let winner = if leader_wins { self.leader } else { who };
                self.tricks[idx(winner)] += 1;
                self.leader = winner;
            }
        }
    }

    fn outcome(&self) -> Option<Outcome> {
        let (a, b) = (self.tricks[0], self.tricks[1]);
        if (a + b) as usize == HAND {
            Some(if a > b {
                Outcome::Win(Player::First)
            } else {
                Outcome::Win(Player::Second)
            })
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{count_outcomes, perft};

    #[test]
    fn rejects_bad_deals() {
        assert!(MiniTrick::new([1, 2, 3, 4, 5], [5, 6, 7, 8, 9]).is_err());
        assert!(MiniTrick::new([1, 1, 3, 4, 5], [6, 7, 8, 9, 10]).is_err());
        assert!(MiniTrick::new([0, 2, 3, 4, 5], [6, 7, 8, 9, 10]).is_err());
        assert!(MiniTrick::new([1, 2, 3, 4, 5], [6, 7, 8, 9, 11]).is_err());
    }

    #[test]
    fn perft_follows_hand_sizes() {
        // Ply k offers 5,5,4,4,3,3,2,2,1,1 cards, whoever is to move.
        let want = [1, 5, 25, 100, 400, 1200, 3600, 7200, 14400, 14400, 14400];
        let g = MiniTrick::demo();
        for (d, &w) in want.iter().enumerate() {
            assert_eq!(perft(&g, d as u32), w, "depth {d}");
        }
    }

    #[test]
    fn every_game_has_a_winner() {
        let (a, b, d) = count_outcomes(&MiniTrick::demo());
        assert_eq!(a + b + d, 14400);
        assert_eq!(d, 0);
        // Reference value from an independent brute-force script (Python), see docs/GAMES.md.
        assert_eq!((a, b), (3240, 11160));
    }

    #[test]
    fn highest_card_takes_the_trick() {
        let mut g = MiniTrick::demo();
        g.apply(9);
        assert_eq!(g.to_move(), Player::Second);
        g.apply(10);
        assert_eq!(g.tricks(), (0, 1));
        assert_eq!(g.to_move(), Player::Second, "winner leads");
        g.apply(2);
        g.apply(3);
        assert_eq!(g.tricks(), (1, 1));
        assert_eq!(g.to_move(), Player::First);
    }
}
