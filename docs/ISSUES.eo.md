# ARBITRU — la unuaj dek taskoj

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · **Esperanto** · [Latina](ISSUES.la.md)

Kreu ilin en GitHub per `scripts/create-issues.sh OWNER/REPO`. Komentu en problemo por postuli ĝin.

1. **Specifu la formaton `.arb` v0 (EBNF) en `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Kapo (`game`, `board`, `players`), sekcioj `pieces`, `setup`, `moves`, `end`. Komencu de tio, kion akceptas `parse_header`; inkluzivu 3 elaborajn ekzemplojn (tic-tac-toe, Connect Four, Gomoku).

2. **Analizilo por tabulaj deklaroj: krado, heksagono, grafeo** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Redonu tipitan `Board`; malakceptu sensencaĵon kun linionumeroj.

3. **Movaj primitivoj: leaper, rider, hopper — komponeblaj** — `help wanted`, `area:rules`
   Realigu ilin kiel funkciojn super `Board` kun unuo-testoj sur malgrandaj tabuloj; neniu ludospecifa kodo.

4. **Ludo kiel datumoj: angla damludo en `games/draughts.arb`** — `help wanted`, `area:games`
   Inkluzivas devigan kapton kaj multoblan saltadon. Konformeco: perft-valoroj el publikigita fonto (citu ĝin).

5. **Ludo kiel datumoj: Connect Four kaj Gomoku** — `good first issue`, `area:games`
   Du dosieroj `.arb` plus perft-/rezultaj testoj. Elektu unu, diru tion en la problemo.

6. **Ludo kiel datumoj: ŝaka variaĵo (Los Alamos, Capablanca aŭ Racing Kings)** — `help wanted`, `area:games`
   Bezonas difinojn de pecoj, promocion kaj ŝakregulojn nur el la datumdosiero. Citu la fonton de la reguloj.

7. **Konformeca ilaro: perft-dosieroj sub `tests/perft/`** — `good first issue`, `tests`
   Malgranda TSV-formato `position<TAB>depth<TAB>count` kaj testo-rulilo, kiu malsukcesas kun legebla diferenco.

8. **Ĝenerala MCTS-ludanto (hazardaj ludoj) super `Game`** — `help wanted`, `area:ai`
   Greniga hazardgenerilo sen eksteraj kestoj nuntempe; venku hazardan ludanton ≥ 90 % en tic-tac-toe kaj Connect Four.

9. **Kaŝita informo kaj ŝanco: grenigitaj miksadoj, ĵetkuboj, partaj vidoj** — `help wanted`, `area:rules`
   Etendu la trajton zorge (determinigo). Unue dezajna noto, kodo post kontrolado.

10. **WebAssembly-konstruo kaj ludejo-paĝo por la ludoj** — `help wanted`, `area:wasm`
   Konstruo `wasm32-unknown-unknown`, senmova paĝo sub `docs/demo/` por ludi tic-tac-toe kontraŭ MCTS.
