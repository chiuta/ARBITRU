# ARBITRU — Motor universal rregullash për lojëra me tabelë, me letra, me zare dhe enigma, me një gjuhë deklarative rregullash.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versioni: 0.1.0-alpha.1 · Përditësimi i fundit: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Gjendja

Skelet i hershëm (pre-alpha): workspace-i ndërtohet dhe testet kalojnë në CI. Çdo veçori e planifikuar është një detyrë e hapur te `docs/issues/`.

## Fusha e planifikuar

- Një format deklarativ rregullash `.arb` (v0, i specifikuar në EBNF) dhe një parser për tabela me rrjetë, gjashtëkëndore dhe grafe.
- Primitiva lëvizjeje të kompozueshme: leaper, rider dhe hopper.
- Lojëra si të dhëna: damë angleze, «Katër në rresht», Gomoku dhe një variant shahu (Los Alamos, Capablanca ose Racing Kings).
- Një kornizë përputhshmërie e bazuar në skedarë perft dhe një lojtar i përgjithshëm me kërkim në pemën Monte Carlo.
- Informacion i fshehur dhe rastësi (përzierje me seed, zare, pamje të pjesshme) dhe një faqe playground në WebAssembly.

Asnjëra prej tyre nuk është zbatuar ende: çdo pikë është një detyrë e hapur te `docs/issues/`.

## Ndërtimi dhe testimi

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Si të kontribuoni

Lexoni `CONTRIBUTING.md`, zgjidhni një detyrë me etiketën `good first issue` nga `docs/issues/` dhe hapni një pull request. Asnjë kontribut nuk është shumë i vogël: një rresht tabele, një test ose një përkthim llogaritet.

## Zbatim i pavarur

Shkruar nga specifikime publike dhe tekste shkollore; nuk është kopjuar kod burimor i palëve të treta (shih `CLEANROOM.md`).

<!-- fff:quality:start -->
## Cilësia dhe siguria

Kontrolluar lokalisht më 2026-12-18 me Rust 1.97.0 (stable):

- `cargo fmt --all --check` — kalon
- `cargo clippy --workspace --all-targets -- -D warnings` — kalon
- `cargo test --workspace` — kalon
- `cargo audit` — kalon (0 cenueshmëri), shih «Auditimi i varësive» më poshtë; Dependabot gjithashtu ndjek çdo javë varësitë e Cargo dhe GitHub Actions.

Cilësia e faqes, e matur me Lighthouse 12.8.2 te `index.html` më 2026-12-18 (emulim për pajisje mobile, 4G i kufizuar, server lokal pa kompresim): **Performanca 97 · Aksesueshmëria 100 · Praktikat më të mira 100 · SEO 92**. Auditimi i vetëm i dështuar është `robots-txt`: CSP-ja e rreptë (`default-src 'none'`, pa `connect-src`) e pengon Lighthouse të shkarkojë `robots.txt`; CSP-ja nuk u lehtësua për të përmirësuar rezultatin. Të njëjtat numra shfaqen në dialogun «Cilësia dhe siguria» të aplikacionit (`index.html?calitate` ose `#calitate`).

Raportoni cenueshmëritë privatisht, shih [SECURITY.sq.md](SECURITY.sq.md).

## Auditimi i varësive

Kontrolluar më 2026-12-18 me `cargo audit` 0.23.0 kundrejt bazës së të dhënave të këshillave RustSec (1662 këshilla, commit `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 cenueshmëri, 0 paralajmërime** (kodi i daljes 0).
- U skanuan 2 crate: crate-et e vetë workspace-it `arbitru-core` dhe `arbitru-cli`. `Cargo.lock` nuk përmban varësi nga crates.io ose git, ndaj nuk kishte çfarë të përditësohej (`cargo update` nuk qe i nevojshëm) dhe nuk pritet asnjë përditësim i madh.
- Rezultati vlen vetëm për `Cargo.lock` aktual: ekzekutoni sërish `cargo audit -f Cargo.lock` sa herë që shtohet ose përditësohet një varësi.
<!-- fff:quality:end -->

## Licenca

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Mbështetja

Trade-free: pa gjurmim dhe pa reklama. Nëse është e dobishme, mund ta mbështesni autorin: https://buymeacoffee.com/echo.of.the.strings
