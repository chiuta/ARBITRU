# ARBITRU — Universala regulmotoro por tabulludoj, kartludoj, ĵetkubaj ludoj kaj enigmoj, kun deklara regullingvo.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versio: 0.1.0-alpha.1 · Laste ĝisdatigita: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Stato

Frua skeleto (pre-alpha): la workspace konstruiĝas kaj la testoj trapasas en CI. Ĉiu planita funkcio estas malferma tasko en `docs/issues/`.

## Planita amplekso

- Deklara regulformato `.arb` (v0, specifita en EBNF) kaj analizilo por kradaj, heksagonaj kaj grafeaj tabuloj.
- Kombineblaj primitivoj de movo: leaper, rider kaj hopper.
- Ludoj kiel datumoj: angla damludo, «Kvar en vico», Gomoku kaj ŝakvariaĵo (Los Alamos, Capablanca aŭ Racing Kings).
- Konformeca testaro bazita sur perft-dosieroj kaj ĝenerala ludanto per Monte-Carlo arbo-serĉo.
- Kaŝita informo kaj hazardo (miksadoj kun seed, ĵetkuboj, partaj vidoj) kaj paĝo-ludejo (playground) en WebAssembly.

Nenio el tio ankoraŭ estas realigita: ĉiu punkto estas malferma tasko en `docs/issues/`.

## Konstruado kaj testado

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Kiel kontribui

Legu `CONTRIBUTING.md`, elektu taskon kun la etikedo `good first issue` el `docs/issues/` kaj malfermu pull request. Neniu kontribuo estas tro malgranda: tabellinio, testo aŭ traduko ankaŭ validas.

## Sendependa realigo

Verkita laŭ publikaj specifoj kaj lernolibroj; neniu fremda fontkodo estas kopiita (vidu `CLEANROOM.md`).

<!-- fff:quality:start -->
## Kvalito kaj sekureco

Kontrolita loke je 2026-12-18 per Rust 1.97.0 (stable):

- `cargo fmt --all --check` — sukcesas
- `cargo clippy --workspace --all-targets -- -D warnings` — sukcesas
- `cargo test --workspace` — sukcesas
- `cargo audit` — sukcesas (0 vundeblecoj), vidu «Revizio de dependecoj» sube; Dependabot ankaŭ semajne kontrolas la dependecojn de Cargo kaj GitHub Actions.

Paĝa kvalito, mezurita per Lighthouse 12.8.2 sur `index.html` je 2026-12-18 (poŝtelefona emulado, limigita 4G, loka servilo sen kunpremo): **Rendimento 97 · Alirebleco 100 · Bonaj praktikoj 100 · SEO 92**. La sola malsukcesa revizio estas `robots-txt`: la strikta CSP (`default-src 'none'`, sen `connect-src`) malhelpas Lighthouse elŝuti `robots.txt`; la CSP ne estis mildigita por plibonigi la poentaron. La samaj nombroj estas montrataj en la dialogo «Kvalito kaj sekureco» de la aplikaĵo (`index.html?calitate` aŭ `#calitate`).

Raportu vundeblecojn private, vidu [SECURITY.eo.md](SECURITY.eo.md).

## Revizio de dependecoj

Kontrolita je 2026-12-18 per `cargo audit` 0.23.0 kontraŭ la konsilaro-datumbazo RustSec (1662 konsiloj, commit `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 vundeblecoj, 0 avertoj** (elira kodo 0).
- Skanitaj estis 2 crate-oj: la propraj crate-oj de la workspace `arbitru-core` kaj `arbitru-cli`. `Cargo.lock` enhavas neniujn dependecojn el crates.io aŭ git, do ne estis kion ĝisdatigi (`cargo update` ne necesis) kaj neniu granda ĝisdatigo pendas.
- La rezulto validas nur por la nuna `Cargo.lock`: rulu denove `cargo audit -f Cargo.lock` ĉiufoje kiam dependeco estas aldonita aŭ ĝisdatigita.
<!-- fff:quality:end -->

## Licenco

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Subteno

Trade-free: sen spurado kaj sen reklamoj. Se tio utilas, vi povas subteni la aŭtoron: https://buymeacoffee.com/echo.of.the.strings
