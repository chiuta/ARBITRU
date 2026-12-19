# ARBITRU — Machina regularum universalis ad ludos tabulae, chartarum, tesserarum et aenigmatum, cum lingua regularum declarativa.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina** · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versio: 0.1.0-alpha.1 · Novissime renovatum: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Status

Primum schema (pre-alpha): workspace aedificatur et probationes in CI transeunt. Omnis functio designata est opus apertum in `docs/issues/`.

## Ambitus propositus

- Forma regularum declarativa `.arb` (v0, in EBNF definita) et analysator ad tabulas reticulatas, hexagonales et graphicas.
- Primitiva motus componibilia: leaper, rider et hopper.
- Ludi ut data: latrunculi Anglici, Connect Four, Gomoku et varians scacchorum (Los Alamos, Capablanca vel Racing Kings).
- Compages conformitatis in fasciculis perft fundata et lusor generalis cum quaestione arboris Monte Carlo.
- Notitia occulta et casus (permixtiones cum seed, tesserae, visiones partiales) et pagina ludicra (playground) in WebAssembly.

Nihil horum adhuc effectum est: quodque est opus apertum in `docs/issues/`.

## Compilatio et probatio

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Quomodo adiuves

Lege `CONTRIBUTING.md`, elige opus cum nota `good first issue` ex `docs/issues/` et aperi pull request. Nulla collatio nimis parva est: linea tabulae, probatio vel translatio quoque numeratur.

## Implementatio independens

Ex specificationibus publicis et libris scholasticis scripta; nullus codex fontis tertiorum exscriptus est (vide `CLEANROOM.md`).

<!-- fff:quality:start -->
## Qualitas et securitas

Localiter probatum die 2026-12-18 cum Rust 1.97.0 (stable):

- `cargo fmt --all --check` — transit
- `cargo clippy --workspace --all-targets -- -D warnings` — transit
- `cargo test --workspace` — transit
- `cargo audit` — transit (0 vulnerabilitates), vide «Recognitio dependentiarum» infra; Dependabot etiam singulis hebdomadibus dependentias Cargo et GitHub Actions observat.

Qualitas paginae, mensurata per Lighthouse 12.8.2 in `index.html` die 2026-12-18 (simulatio telephoni mobilis, 4G coartata, servitrum locale sine compressione): **Celeritas 97 · Accessibilitas 100 · Optimae praxes 100 · SEO 92**. Sola recognitio non transiens est `robots-txt`: CSP stricta (`default-src 'none'`, sine `connect-src`) prohibet quominus Lighthouse `robots.txt` deferat; CSP non est laxata ut aestimatio melior fieret. Eadem numeri in dialogo «Qualitas et securitas» applicationis monstrantur (`index.html?calitate` vel `#calitate`).

Vulnerabilitates privatim nuntia, vide [SECURITY.la.md](SECURITY.la.md).

## Recognitio dependentiarum

Probatum die 2026-12-18 per `cargo audit` 0.23.0 contra datorum monitorum RustSec (1662 monita, commit `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 vulnerabilitates, 0 admonitiones** (codex exitus 0).
- 2 crates perscrutata sunt: crates ipsius workspace `arbitru-core` et `arbitru-cli`. `Cargo.lock` nullas dependentias ex crates.io vel git continet; itaque nihil erat renovandum (`cargo update` non necessarium fuit) et nulla maior renovatio exspectatur.
- Eventus solum `Cargo.lock` currentem attingit: iterum curre `cargo audit -f Cargo.lock` quotiens dependentia additur vel renovatur.
<!-- fff:quality:end -->

## Licentia

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Auxilium

Trade-free: sine vestigatione et sine praeconiis. Si utile est, auctorem iuvare potes: https://buymeacoffee.com/echo.of.the.strings
