# ARBITRU — prima decem munera

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · **Latina**

Crea ea in GitHub per `scripts/create-issues.sh OWNER/REPO`. In quaestione commentare ut eam suscipias.

1. **Formam `.arb` v0 (EBNF) in `docs/ARB-FORMAT.md` specifica** — `help wanted`, `docs`, `area:language`
   Caput (`game`, `board`, `players`), sectiones `pieces`, `setup`, `moves`, `end`. Ab eo quod `parse_header` accipit incipe; tria exempla elaborata adde (tic-tac-toe, Connect Four, Gomoku).

2. **Analyzator declarationum tabulae: grid, hex, graph** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Typum `Board` redde; absurda cum numeris linearum reice.

3. **Primitiva motus: leaper, rider, hopper — componibilia** — `help wanted`, `area:rules`
   Ea ut functiones super `Board` cum probationibus unitariis in tabulis parvis effice; nullus codex ludo proprius.

4. **Ludus ut data: latrunculi Anglici in `games/draughts.arb`** — `help wanted`, `area:games`
   Captionem necessariam et saltus multiplices includit. Conformitas: valores perft ex fonte edito (cita eum).

5. **Ludus ut data: Connect Four et Gomoku** — `good first issue`, `area:games`
   Duo files `.arb` cum probationibus perft/eventus. Unum elige et in quaestione dic.

6. **Ludus ut data: varians scachorum (Los Alamos, Capablanca vel Racing Kings)** — `help wanted`, `area:games`
   Definitiones figurarum, promotionis et regularum scacchi ex solo file datorum requirit. Fontem regularum cita.

7. **Harnesium conformitatis: files perft sub `tests/perft/`** — `good first issue`, `tests`
   Forma TSV parva `position<TAB>depth<TAB>count` et probator qui cum differentia legibili deficit.

8. **Lusor MCTS genericus (decursus fortuiti) super `Game`** — `help wanted`, `area:ai`
   RNG seminatum sine crates externis in praesentia; lusorem fortuitum ≥ 90% in tic-tac-toe et Connect Four vince.

9. **Informatio occulta et casus: permutationes seminatae, tesserae, species partiales** — `help wanted`, `area:rules`
   Traitum caute extende (determinisatio). Primum nota consilii, post recensionem codex.

10. **Aedificatio WebAssembly et pagina ludorum experiendorum** — `help wanted`, `area:wasm`
   Aedificatio `wasm32-unknown-unknown`, pagina statica sub `docs/demo/` ad tic-tac-toe contra MCTS ludendum.
