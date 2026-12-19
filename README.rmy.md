# ARBITRU — Universalno motori e regulengo vaš khelimata pe tabla, pe lila, e zaresa thaj puzzle, e deklarativone ćhibasa vaš e regule.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versija: 0.1.0-alpha.1 · Agorutno nevjaripen: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Statuso

Angluno skeleto (pre-alpha): o workspace kerdjol thaj e testura nakhen ande CI. Sako planuime funkcija si jekh putardi buti ando `docs/issues/`.

## So si planuime

- Jekh deklarativno formato e regulengo `.arb` (v0, ramome ande EBNF) thaj jekh parseri vaš e tabla grid, hex thaj graf.
- E primitive e miškimaske so šaj phandaven pes: leaper, rider thaj hopper.
- Khelimata sar data: engleziki dama, Connect Four, Gomoku thaj jekh variacija e šaxoske (Los Alamos, Capablanca vaj Racing Kings).
- Jekh sistemo e verifikimasko e konformitetoske pe fajlura perft thaj jekh generiko khelno pe Monte Carlo tree search.
- Garavdi informacija thaj šansa (xoxarimata e seed-sa, zaria, partsijalne dikhimata) thaj jekh pagina playground ande WebAssembly.

Khanči katar kava naj akana implementuime: sako punkto si jekh putardi buti ando `docs/issues/`.

## Keripen thaj testura

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Sar te ajutines

Dikh `CONTRIBUTING.md`, alosar jekh buti e etiketasa `good first issue` katar `docs/issues/` thaj putar jekh pull request. Nijekh kontributo naj but cikno: jekh rindo ande tabla, jekh test vaj jekh prevodo ginavel pes.

## Korkori implementacija

Ramome katar publike specifikacije thaj sikavne lila; ni jekh avrutno kodo naj kopiruime (dikh `CLEANROOM.md`).

<!-- fff:quality:start -->
## Kvaliteta thaj sigurnost

Verifikuime lokalno 2026-12-18 e Rust 1.97.0 (stable)-sa:

- `cargo fmt --all --check` — nakhel
- `cargo clippy --workspace --all-targets -- -D warnings` — nakhel
- `cargo test --workspace` — nakhel
- `cargo audit` — nakhel (0 vulnerabilitati), dikh «Audito e dependencengo» telal; Dependabot dikhel vi sako kurko e dependenci e Cargo thaj GitHub Actions.

Kvaliteta e paginako, mesurime e Lighthouse 12.8.2-sa pe `index.html` 2026-12-18 (mobilni emulacija, limitirime 4G, lokalno servero bi kompresija): **Performanca 97 · Pristupnost 100 · Lače praktike 100 · SEO 92**. O jekhto audito so na nakhlja si `robots-txt`: o zuralo CSP (`default-src 'none'`, bi `connect-src`) na mukhel e Lighthouse te lel e `robots.txt`; o CSP na sas lokhardo vaš te lašarel pes o skoro. E isto numere dikhen pes ando dialogo «Kvaliteta thaj sigurnost» e aplikacijako (`index.html?calitate` vaj `#calitate`).

Phenen e vulnerabilitati privatno, dikhen [SECURITY.rmy.md](SECURITY.rmy.md).

## Audito e dependencengo

Verifikuime 2026-12-18 e `cargo audit` 0.23.0-sa pe e RustSec advisory database (1662 advisories, `advisory-db` commit `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 vulnerabilitati, 0 avertismente** (exit code 0).
- Skanisarde 2 crates: e korkore crates e workspaceske `arbitru-core` thaj `arbitru-cli`. O `Cargo.lock` na ćhidel dependenci katar crates.io vaj git, kaj naj so te nevjarel pes (o `cargo update` na sas trubul) thaj naj nijekh bari nevjaripen.
- O rezultato si numa vaš o akanutno `Cargo.lock`: kerel palem `cargo audit -f Cargo.lock` sakana kana si dodime vaj nevjardo jekh dependenci.
<!-- fff:quality:end -->

## Licenca

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Pomoš

Trade-free: bi dikhimasko, bi reklame. Te kado si tuke utilo, šaj pomožines e autoros: https://buymeacoffee.com/echo.of.the.strings
