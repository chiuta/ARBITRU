# ARBITRU — Univerzální engine pravidel pro desková, karetní, kostková a logická hry s deklarativním jazykem pravidel.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verze: 0.1.0-alpha.1 · Naposledy aktualizováno: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Stav

Raná kostra (pre-alfa): pracovní prostor (workspace) se sestaví a testy v CI procházejí. Každá plánovaná funkce je otevřený úkol v `docs/issues/`.

## Plánovaný rozsah

- Deklarativní formát pravidel `.arb` (v0, specifikovaný v EBNF) a parser pro mřížkové, hexagonální a grafové desky.
- Skládatelné pohybové primitivy: skokan (leaper), jezdec (rider) a přeskakovač (hopper).
- Hry jako data: anglické dámy, Connect Four, Gomoku a šachová varianta (Los Alamos, Capablanca nebo Racing Kings).
- Testovací sada shody založená na souborech perft a generický hráč s prohledáváním stromu Monte Carlo.
- Skryté informace a náhoda (zasetá zamíchání, kostky, částečné pohledy) a stránka s hřištěm ve WebAssembly.

Nic z toho zatím není implementováno: každá položka je otevřený úkol v `docs/issues/`.

## Sestavení a testy

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Přispívání

Přečtěte si `CONTRIBUTING.md`, vyberte si úkol označený `good first issue` z `docs/issues/` a otevřete pull request. Žádný příspěvek není příliš malý: počítá se řádek tabulky, test i překlad.

## Nezávislá implementace

Napsáno podle veřejných specifikací a učebnic; žádný zdrojový kód třetích stran se nekopíruje (viz `CLEANROOM.md`).

## Licence

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Bez obchodování (trade-free): bez sledování, bez reklam. Pokud je to užitečné, můžete autora podpořit: https://buymeacoffee.com/echo.of.the.strings
