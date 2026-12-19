# ARBITRU — Universal rules engine for board, card, dice and puzzle games, with a declarative rule language.

**English** · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Version: 0.1.0-alpha.1 · Last updated: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Status

Early skeleton (pre-alpha): the workspace builds and the tests pass in CI. Every planned feature is an open task in `docs/issues/`.

## Planned scope

- A declarative `.arb` rules format (v0, specified in EBNF) and a parser for grid, hex and graph boards.
- Composable movement primitives: leaper, rider and hopper.
- Games as data: English draughts, Connect Four, Gomoku and a chess variant (Los Alamos, Capablanca or Racing Kings).
- A conformance harness based on perft files, and a generic Monte Carlo tree search player.
- Hidden information and chance (seeded shuffles, dice, partial views), and a WebAssembly playground page.

None of this is implemented yet: each item is an open task in `docs/issues/`.

## Build and test

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Contribute

Read `CONTRIBUTING.md`, pick a task labelled `good first issue` from `docs/issues/` and open a pull request. No contribution is too small: a table row, a test or a translation counts.

## Independent implementation

Written from public specifications and textbooks; no third-party source code is copied (see `CLEANROOM.md`).

## Calitate și securitate / Quality and security

Checked locally on 2026-12-18 with Rust 1.97.0 (stable):

- `cargo fmt --all --check` — passes
- `cargo clippy --workspace --all-targets -- -D warnings` — passes
- `cargo test --workspace` — passes
- `cargo audit` — passes (0 vulnerabilities), see "Audit dependențe / Dependency audit" below; Dependabot also watches Cargo and GitHub Actions dependencies weekly.

Page quality, measured with Lighthouse 12.8.2 on `index.html` on 2026-12-18 (mobile emulation, throttled 4G, local server without compression): **Performance 97 · Accessibility 100 · Best practices 100 · SEO 92**. The only failed audit is `robots-txt`: the strict CSP (`default-src 'none'`, no `connect-src`) keeps Lighthouse from downloading `robots.txt`; the CSP was not relaxed to improve the score. The same numbers are shown in the app's "Quality and security" dialog (`index.html?calitate` or `#calitate`).

Report vulnerabilities privately, see [SECURITY.md](SECURITY.md).

## Audit dependențe / Dependency audit

Checked on 2026-12-18 with `cargo audit` 0.23.0 against the RustSec advisory database (1662 advisories, `advisory-db` commit `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 vulnerabilities, 0 warnings** (exit code 0).
- 2 crates scanned: the workspace's own `arbitru-core` and `arbitru-cli`. `Cargo.lock` holds no crates.io or git dependencies, so there was nothing to update (`cargo update` was not needed) and no major upgrade is pending.
- The result covers the current `Cargo.lock` only: re-run `cargo audit -f Cargo.lock` whenever a dependency is added or updated.

## License

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Support

Trade-free: no tracking, no ads. If it is useful, you can support the author: https://buymeacoffee.com/echo.of.the.strings
