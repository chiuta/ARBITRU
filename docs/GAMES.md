# Reference games

Three complete rule sets live in `arbitru-core`. They are the oracles that the future `.arb` interpreter must reproduce. All three implement the `Game` trait and are covered by tests (`cargo test`).

| Game | Module | Kind | Check numbers in tests |
|---|---|---|---|
| Tic-tac-toe | `lib.rs` (`TicTacToe`) | 3x3 board | perft 1..9 and 255,168 complete games: 131,184 / 77,904 / 46,080 |
| Mini-trick | `trick.rs` (`MiniTrick`) | simple card game | 14,400 complete games: 3,240 / 11,160 / 0 (independent Python brute force) |
| English draughts | `draughts.rs` (`Draughts`) | 8x8 board, mandatory capture, multi-jumps | perft 1..7 = 7, 49, 302, 1469, 7361, 36768, 179740; deeper (release, ignored test): 845931, 3963680 |

## Mini-trick (original, simple)
Two players, five cards each (ranks 1..10, no suits), hands fixed by the constructor (`MiniTrick::demo()` deals odd against even). The leader plays a card, the other answers, the higher rank wins the trick and leads. Five tricks, most tricks wins (never a draw). Perfect information: shuffling and hidden hands are a later issue (`docs/issues/09-*`).

## English draughts
Standard public rules: men move and capture diagonally forward, kings in all four directions, capturing is compulsory and a jump sequence must be completed, a man that lands on the far row is crowned and its move ends, a side without a legal move loses. Draw by `QUIET_LIMIT` (80 plies without a capture or man move) exists only so that random playouts terminate. The perft convention is the usual one: a multi-jump counts as one move. The numbers above are the commonly published English-draughts perft values; our engine, written from the rules alone, reproduces them, which is the evidence for the move generator.

## Command line
```
arbitru games
arbitru --game draughts perft 6
arbitru --game trick outcomes
arbitru --game draughts play 42     # seeded random game, prints the moves in algebraic notation
```
