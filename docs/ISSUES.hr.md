# ARBITRU — prvih deset zadataka

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · **Hrvatski** · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Izradite ih na GitHubu pomoću `scripts/create-issues.sh OWNER/REPO`. Komentirajte issue da biste ga preuzeli.

1. **Specificirati format `.arb` v0 (EBNF) u `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Zaglavlje (`game`, `board`, `players`), odjeljci `pieces`, `setup`, `moves`, `end`. Krenuti od onoga što `parse_header` prihvaća; uključiti 3 razrađena primjera (križić-kružić, Connect Four, Gomoku).

2. **Parser za deklaracije ploče: grid, hex, graph** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Vratiti tipizirani `Board`; odbiti besmislice s brojevima redaka.

3. **Primitivi kretanja: leaper, rider, hopper — složivi** — `help wanted`, `area:rules`
   Implementirati ih kao funkcije nad `Board` s jediničnim testovima na malim pločama; bez kôda specifičnog za igru.

4. **Igra kao podaci: engleske dame u `games/draughts.arb`** — `help wanted`, `area:games`
   Uključuje obvezno uzimanje i višestruke skokove. Sukladnost: perft vrijednosti iz objavljenog izvora (navesti ga).

5. **Igra kao podaci: Connect Four i Gomoku** — `good first issue`, `area:games`
   Dvije `.arb` datoteke plus perft/ishod testovi. Odaberite jednu i navedite to u issueu.

6. **Igra kao podaci: šahovska varijanta (Los Alamos, Capablanca ili Racing Kings)** — `help wanted`, `area:games`
   Zahtijeva definicije figura, promociju i pravila šaha isključivo iz datoteke s podacima. Navesti izvor pravila.

7. **Alat za provjeru sukladnosti: perft datoteke u `tests/perft/`** — `good first issue`, `tests`
   Sićušan TSV format `position<TAB>depth<TAB>count` i pokretač testova koji pada s čitljivom razlikom (diff).

8. **Generički MCTS igrač (nasumične simulacije) nad `Game`** — `help wanted`, `area:ai`
   RNG sa sjemenom bez vanjskih cratea za sada; pobijediti nasumičnog igrača u ≥ 90 % partija na križić-kružiću i Connect Fouru.

9. **Skrivene informacije i slučajnost: promiješanja sa sjemenom, kocke, djelomični prikazi** — `help wanted`, `area:rules`
   Pažljivo proširiti trait (determinizacija). Prvo bilješka o dizajnu, kôd nakon recenzije.

10. **WebAssembly izgradnja i stranica za isprobavanje igara** — `help wanted`, `area:wasm`
   Izgradnja za `wasm32-unknown-unknown`, statična stranica u `docs/demo/` za igranje križića-kružića protiv MCTS-a.
