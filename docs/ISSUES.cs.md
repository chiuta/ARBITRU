# ARBITRU — prvních deset úkolů

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · **Čeština** · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvořte je na GitHubu pomocí `scripts/create-issues.sh OWNER/REPO`. Úkol si přivlastníte komentářem u příslušného issue.

1. **Specifikovat formát `.arb` v0 (EBNF) v `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Hlavička (`game`, `board`, `players`), sekce `pieces`, `setup`, `moves`, `end`. Vyjděte z toho, co přijímá `parse_header`; přidejte 3 vypracované příklady (kolečka a křížky, Connect Four, Gomoku).

2. **Parser deklarací hrací desky: mřížka, hex, graf** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Vraťte typovaný `Board`; nesmysly odmítněte s čísly řádků.

3. **Pohybové primitivy: skokan, jezdec, přeskakovač — skládatelné** — `help wanted`, `area:rules`
   Implementujte je jako funkce nad `Board` s jednotkovými testy na malých deskách; žádný kód specifický pro hru.

4. **Hra jako data: anglické dámy v `games/draughts.arb`** — `help wanted`, `area:games`
   Zahrnuje povinné braní a vícenásobné skoky. Shoda: hodnoty perft z publikovaného zdroje (uveďte ho).

5. **Hra jako data: Connect Four a Gomoku** — `good first issue`, `area:games`
   Dva soubory `.arb` plus testy perft/výsledku. Vyberte si jednu a napište to do issue.

6. **Hra jako data: šachová varianta (Los Alamos, Capablanca nebo Racing Kings)** — `help wanted`, `area:games`
   Vyžaduje definice figur, proměnu a pravidla šachu pouze z datového souboru. Uveďte zdroj pravidel.

7. **Testovací nástroj shody: soubory perft v `tests/perft/`** — `good first issue`, `tests`
   Drobný formát TSV `position<TAB>depth<TAB>count` a spouštěč testů, který selže s čitelným rozdílem.

8. **Obecný hráč MCTS (náhodné simulace) nad `Game`** — `help wanted`, `area:ai`
   Generátor náhodných čísel se zadaným seedem bez externích crates; zatím porazit náhodného hráče alespoň v 90 % případů v kolečkách a křížcích a Connect Four.

9. **Skryté informace a náhoda: míchání se seedem, kostky, částečné pohledy** — `help wanted`, `area:rules`
   Opatrně rozšiřte trait (determinizace). Nejdřív návrhová poznámka, kód až po schválení.

10. **Sestavení pro WebAssembly a stránka hřiště pro hry** — `help wanted`, `area:wasm`
   Sestavení `wasm32-unknown-unknown`, statická stránka v `docs/demo/`, na které si lze zahrát kolečka a křížky proti MCTS.
