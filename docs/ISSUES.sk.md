# ARBITRU — prvých desať úloh

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · **Slovenčina** · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvorte ich na GitHube pomocou `scripts/create-issues.sh OWNER/REPO`. Úlohu si zaberiete komentárom v issue.

1. **Špecifikovať formát `.arb` v0 (EBNF) v `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Hlavička (`game`, `board`, `players`), sekcie `pieces`, `setup`, `moves`, `end`. Vychádzať z toho, čo akceptuje `parse_header`; pridať 3 vypracované príklady (piškvorky 3×3, Connect Four, Gomoku).

2. **Parser deklarácií dosky: mriežka, hex, graf** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Vrátiť typovaný `Board`; nezmyselné vstupy odmietnuť s číslami riadkov.

3. **Pohybové primitíva: leaper, rider, hopper — skladateľné** — `help wanted`, `area:rules`
   Implementovať ich ako funkcie nad `Board` s jednotkovými testami na malých doskách; žiadny kód špecifický pre hru.

4. **Hra ako dáta: anglická dáma v `games/draughts.arb`** — `help wanted`, `area:games`
   Zahŕňa povinné branie a viacnásobný skok. Zhoda: hodnoty perft z publikovaného zdroja (uveďte ho).

5. **Hra ako dáta: Connect Four a Gomoku** — `good first issue`, `area:games`
   Dva súbory `.arb` plus testy perft/výsledku. Vyberte si jednu a napíšte to do issue.

6. **Hra ako dáta: šachový variant (Los Alamos, Capablanca alebo Racing Kings)** — `help wanted`, `area:games`
   Vyžaduje definície figúr, pravidlá premeny a šachu iba z dátového súboru. Uveďte zdroj pravidiel.

7. **Konformný testovací systém: súbory perft v `tests/perft/`** — `good first issue`, `tests`
   Malý formát TSV `position<TAB>depth<TAB>count` a spúšťač testov, ktorý zlyhá s čitateľným rozdielom.

8. **Všeobecný hráč MCTS (náhodné simulácie) nad `Game`** — `help wanted`, `area:ai`
   Zatiaľ RNG so seedom bez externých crate-ov; poraziť náhodného hráča aspoň v 90 % partií v piškvorkách 3×3 a v Connect Four.

9. **Skryté informácie a náhoda: zamiešanie so seedom, kocky, čiastočné pohľady** — `help wanted`, `area:rules`
   Opatrne rozšíriť trait (determinizácia). Najprv návrhová poznámka, kód až po recenzii.

10. **Zostavenie pre WebAssembly a ihrisko pre hry** — `help wanted`, `area:wasm`
   Zostavenie `wasm32-unknown-unknown`, statická stránka v `docs/demo/`, kde si zahráte piškvorky 3×3 proti MCTS.
