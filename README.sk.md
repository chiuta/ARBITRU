# ARBITRU — Univerzálny engine pravidiel pre stolové, kartové, kockové a hlavolamové hry s deklaratívnym jazykom pravidiel.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzia: 0.1.0-alpha.1 · Naposledy aktualizované: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Stav

Raná kostra (pred-alfa): pracovný priestor (workspace) sa zostaví a testy v CI prechádzajú. Každá plánovaná funkcia je otvorená úloha v `docs/issues/`.

## Plánovaný rozsah

- Deklaratívny formát pravidiel `.arb` (v0, špecifikovaný v EBNF) a parser pre mriežkové, hexagonálne a grafové dosky.
- Skladateľné pohybové primitíva: skokan (leaper), jazdec (rider) a preskakovač (hopper).
- Hry ako dáta: anglické dáma, Connect Four, Gomoku a šachový variant (Los Alamos, Capablanca alebo Racing Kings).
- Testovacia súprava zhody založená na súboroch perft a generický hráč s prehľadávaním stromu Monte Carlo.
- Skryté informácie a náhoda (zasiate zamiešania, kocky, čiastočné pohľady) a stránka s ihriskom vo WebAssembly.

Nič z toho zatiaľ nie je implementované: každá položka je otvorená úloha v `docs/issues/`.

## Zostavenie a testy

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Prispievanie

Prečítajte si `CONTRIBUTING.md`, vyberte si úlohu označenú `good first issue` z `docs/issues/` a otvorte pull request. Žiadny príspevok nie je príliš malý: počíta sa riadok tabuľky, test aj preklad.

## Nezávislá implementácia

Napísané na základe verejných špecifikácií a učebníc; nekopíruje sa žiadny zdrojový kód tretích strán (pozri `CLEANROOM.md`).

## Licencia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Bez obchodovania (trade-free): bez sledovania, bez reklám. Ak je to pre vás užitočné, môžete autora podporiť: https://buymeacoffee.com/echo.of.the.strings
