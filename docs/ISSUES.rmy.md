# ARBITRU — e angluna deš buti

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · **Romani čhib** · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Kera len ko GitHub le `scripts/create-issues.sh OWNER/REPO`. Pišin jekh komentar ko issue te phenes kaj lea les.

1. **Specifikin o `.arb` v0 format (EBNF) ando `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Header (`game`, `board`, `players`), kotora `pieces`, `setup`, `moves`, `end`. Starti katar so primil `parse_header`; thov 3 worked misalurja (tic-tac-toe, Connect Four, Gomoku).

2. **Parser vaś e board deklaracije: grid, hex, graph** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Irin jekh tipuime `Board`; na primin o nonsens le rigengere numerenca.

3. **Movement primitives: leaper, rider, hopper — kompozabile** — `help wanted`, `area:rules`
   Implementin len sar funkcije pe `Board` le unit testurjenca pe cikne boardurja; bi game-specific kod.

4. **Game sar data: English draughts ando `games/draughts.arb`** — `help wanted`, `area:games`
   Si ande mandatory capture thaj multi-jump. Conformance: perft vrednostura katar jekh publikuime izvor (phen les).

5. **Game sar data: Connect Four thaj Gomoku** — `good first issue`, `area:games`
   Duj `.arb` file-urja thaj perft/outcome testurja. Alav jekh, phen kava ando issue.

6. **Game sar data: jekh chess varianta (Los Alamos, Capablanca vaj Racing Kings)** — `help wanted`, `area:games`
   Mangel piece definicije, promotion thaj check pravilurja samo katar o data file. Phen o izvor le pravilurjenqo.

7. **Conformance harness: perft file-urja tela `tests/perft/`** — `good first issue`, `tests`
   Jekh cikno TSV format `position<TAB>depth<TAB>count` thaj jekh test runner so našavel le jekh citibilo diff.

8. **Generic MCTS player (random playouts) pe `Game`** — `help wanted`, `area:ai`
   Seeded RNG bi avrutne crate-urja dži akana; mar jekh random player ≥ 90% ko tic-tac-toe thaj Connect Four.

9. **Hidden information thaj chance: seeded shuffles, zaria, partial views** — `help wanted`, `area:rules`
   Baril o trait le godjasa (determinisation). Design note angleder, kod pala review.

10. **WebAssembly build thaj jekh playground pagina vaś e games** — `help wanted`, `area:wasm`
   `wasm32-unknown-unknown` build, static pagina tela `docs/demo/` te khelel tic-tac-toe ke MCTS.
