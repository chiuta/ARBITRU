# ARBITRU — dhjetë detyrat e para

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · **Shqip** · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Krijoni ato në GitHub me `scripts/create-issues.sh OWNER/REPO`. Komentoni në një issue për ta marrë.

1. **Specifikoni formatin `.arb` v0 (EBNF) në `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Kreu (`game`, `board`, `players`), seksionet `pieces`, `setup`, `moves`, `end`. Filloni nga ajo që pranon `parse_header`; përfshini 3 shembuj të punuar (tic-tac-toe, Connect Four, Gomoku).

2. **Parser për deklarimet e tabelës: grid, hex, graph** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Ktheni një `Board` të tipizuar; refuzoni marrëzitë me numra rreshtash.

3. **Primitivat e lëvizjes: leaper, rider, hopper — të përbashkueshme** — `help wanted`, `area:rules`
   Zbatojini si funksione mbi `Board` me teste njësi në tabela të vogla; pa kod specifik për lojë.

4. **Loja si të dhëna: damë angleze në `games/draughts.arb`** — `help wanted`, `area:games`
   Përfshin kapjen e detyrueshme dhe kapërcimin e shumëfishtë. Konformiteti: vlera perft nga një burim i publikuar (citojeni).

5. **Loja si të dhëna: Connect Four dhe Gomoku** — `good first issue`, `area:games`
   Dy skedarë `.arb` plus teste perft/rezultati. Zgjidhni njërin dhe thoni në issue.

6. **Loja si të dhëna: një variant shahu (Los Alamos, Capablanca ose Racing Kings)** — `help wanted`, `area:games`
   Kërkon përkufizime figurash, promovim dhe rregulla shahu vetëm nga skedari i të dhënave. Citoni burimin e rregullave.

7. **Mjeti i konformitetit: skedarë perft nën `tests/perft/`** — `good first issue`, `tests`
   Një format i vogël TSV `position<TAB>depth<TAB>count` dhe një ekzekutues testesh që dështon me një diferencë të lexueshme.

8. **Lojtar MCTS gjenerik (lojëra të rastësishme) mbi `Game`** — `help wanted`, `area:ai`
   RNG me farë pa crate të jashtme për tani; mposhtni një lojtar të rastësishëm ≥ 90% në tic-tac-toe dhe Connect Four.

9. **Informacion i fshehur dhe shansi: përzierje me farë, zare, pamje të pjesshme** — `help wanted`, `area:rules`
   Zgjeroni me kujdes trait-in (determinizim). Fillimisht shënim projektimi, kodi pas rishikimit.

10. **Ndërtim WebAssembly dhe një faqe playground për lojërat** — `help wanted`, `area:wasm`
   Ndërtim `wasm32-unknown-unknown`, faqe statike nën `docs/demo/` për të luajtur tic-tac-toe kundër MCTS.
