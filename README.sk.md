# ARBITRU — Univerzálny engine pravidiel pre stolové, kartové a kockové hry a hlavolamy s deklaratívnym jazykom pravidiel.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Verzia: 0.1.0-alpha.1 · Posledná aktualizácia: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Stav

Skorá kostra (pre-alpha): workspace sa zostaví a testy v CI prechádzajú. Každá plánovaná funkcia je otvorená úloha v `docs/issues/`.

## Plánovaný rozsah

- Deklaratívny formát pravidiel `.arb` (v0, špecifikovaný v EBNF) a parser pre mriežkové, hexagonálne a grafové dosky.
- Skladateľné pohybové primitíva: leaper, rider a hopper.
- Hry ako dáta: anglická dáma, Štyri v rade, gomoku a šachový variant (Los Alamos, Capablanca alebo Racing Kings).
- Testovací rámec zhody založený na súboroch perft a všeobecný hráč s vyhľadávaním v strome Monte Carlo.
- Skryté informácie a náhoda (miešanie so seedom, kocky, čiastočné pohľady) a ukážková stránka (playground) vo WebAssembly.

Nič z toho zatiaľ nie je implementované: každá položka je otvorená úloha v `docs/issues/`.

## Zostavenie a testovanie

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Ako prispieť

Prečítajte si `CONTRIBUTING.md`, vyberte si úlohu s označením `good first issue` z `docs/issues/` a otvorte pull request. Žiadny príspevok nie je príliš malý: riadok v tabuľke, test alebo preklad sa počíta.

## Nezávislá implementácia

Napísané z verejných špecifikácií a učebníc; nebol skopírovaný žiadny zdrojový kód tretích strán (pozri `CLEANROOM.md`).

<!-- fff:quality:start -->
## Kvalita a bezpečnosť

Skontrolované lokálne 2026-12-18 s Rustom 1.97.0 (stable):

- `cargo fmt --all --check` — prechádza
- `cargo clippy --workspace --all-targets -- -D warnings` — prechádza
- `cargo test --workspace` — prechádza
- `cargo audit` — prechádza (0 zraniteľností), pozri „Audit závislostí“ nižšie; Dependabot tiež týždenne sleduje závislosti Cargo a GitHub Actions.

Kvalita stránky, zmeraná nástrojom Lighthouse 12.8.2 na `index.html` 2026-12-18 (emulácia mobilného zariadenia, obmedzené 4G, lokálny server bez kompresie): **Výkon 97 · Dostupnosť 100 · Osvedčené postupy 100 · SEO 92**. Jediný neúspešný audit je `robots-txt`: prísna CSP (`default-src 'none'`, bez `connect-src`) bráni nástroju Lighthouse stiahnuť `robots.txt`; CSP sa neuvoľnila kvôli zlepšeniu skóre. Rovnaké čísla zobrazuje dialóg „Kvalita a bezpečnosť“ aplikácie (`index.html?calitate` alebo `#calitate`).

Zraniteľnosti nahlasujte súkromne, pozri [SECURITY.sk.md](SECURITY.sk.md).

## Audit závislostí

Skontrolované 2026-12-18 nástrojom `cargo audit` 0.23.0 voči databáze bezpečnostných upozornení RustSec (1662 upozornení, commit `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 zraniteľností, 0 varovaní** (návratový kód 0).
- Naskenované boli 2 crates: vlastné crates workspace `arbitru-core` a `arbitru-cli`. `Cargo.lock` neobsahuje žiadne závislosti z crates.io ani z gitu, takže nebolo čo aktualizovať (`cargo update` nebol potrebný) a nečaká sa žiadna veľká aktualizácia.
- Výsledok sa vzťahuje iba na aktuálny `Cargo.lock`: spustite `cargo audit -f Cargo.lock` znova vždy, keď sa pridá alebo aktualizuje závislosť.
<!-- fff:quality:end -->

## Licencia

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledovania a reklám. Ak je projekt užitočný, môžete autora podporiť: https://buymeacoffee.com/echo.of.the.strings
