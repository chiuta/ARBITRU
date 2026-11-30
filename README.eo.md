# ARBITRU — Universala regulmotoro por tabulludoj, kartludoj, ĵetkubaj ludoj kaj enigmoj, kun deklara regullingvo.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

Versio: 0.1.0-alpha.1 · Laste ĝisdatigita: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Stato

Frua skeleto (antaŭ-alfa): la laborspaco (workspace) konstruiĝas kaj la testoj sukcesas en CI. Ĉiu planita funkcio estas malferma tasko en `docs/issues/`.

## Planita amplekso

- Deklara regulformato `.arb` (v0, specifita en EBNF) kaj analizilo por kradaj, heksagonaj kaj grafeaj tabuloj.
- Kombineblaj movaj primitivoj: saltanto (leaper), rajdanto (rider) kaj trasaltanto (hopper).
- Ludoj kiel datumoj: angla damludo, Connect Four, Gomoku kaj ŝakvariaĵo (Los Alamos, Capablanca aŭ Racing Kings).
- Konformeca testaro bazita sur perft-dosieroj kaj ĝenerala ludanto kun Montekarla arbosercho.
- Kaŝitaj informoj kaj hazardo (semitaj miksadoj, ĵetkuboj, partaj vidoj) kaj ludeja paĝo en WebAssembly.

Nenio el ĉi tio estas ankoraŭ realigita: ĉiu punkto estas malferma tasko en `docs/issues/`.

## Konstruado kaj testado

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Kontribuo

Legu `CONTRIBUTING.md`, elektu taskon markitan per `good first issue` el `docs/issues/` kaj malfermu pull request. Neniu kontribuo estas tro malgranda: kalkulas tabellinio, testo aŭ traduko.

## Sendependa realigo

Verkita laŭ publikaj specifoj kaj lernolibroj; neniu fontkodo de triaj partioj estas kopiita (vidu `CLEANROOM.md`).

## Licenco

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Subteno

Sen komerco (trade-free): sen spurado, sen reklamoj. Se ĝi utilas al vi, vi povas subteni la aŭtoron: https://buymeacoffee.com/echo.of.the.strings
