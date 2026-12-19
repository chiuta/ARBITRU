# ARBITRU — Univerzální engine pravidel pro desková a karetní hry, hry s kostkami a hlavolamy s deklarativním jazykem pravidel.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Verze: 0.1.0-alpha.1 · Poslední aktualizace: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Stav

Raná kostra (pre-alpha): workspace se sestaví a testy v CI procházejí. Každá plánovaná funkce je otevřený úkol v `docs/issues/`.

## Plánovaný rozsah

- Deklarativní formát pravidel `.arb` (v0, specifikovaný v EBNF) a parser pro mřížkové, hexagonální a grafové desky.
- Skládatelné pohybové primitivy: leaper, rider a hopper.
- Hry jako data: anglická dáma, Čtyři v řadě, gomoku a šachová varianta (Los Alamos, Capablanca nebo Racing Kings).
- Testovací rámec shody založený na souborech perft a obecný hráč využívající prohledávání stromu Monte Carlo.
- Skryté informace a náhoda (míchání se seedem, kostky, částečné pohledy) a ukázková stránka (playground) ve WebAssembly.

Nic z toho zatím není implementováno: každá položka je otevřený úkol v `docs/issues/`.

## Sestavení a testování

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Jak přispět

Přečtěte si `CONTRIBUTING.md`, vyberte si úkol se štítkem `good first issue` z `docs/issues/` a otevřete pull request. Žádný příspěvek není příliš malý: řádek v tabulce, test nebo překlad se počítá.

## Nezávislá implementace

Napsáno podle veřejných specifikací a učebnic; žádný cizí zdrojový kód nebyl zkopírován (viz `CLEANROOM.md`).

<!-- fff:quality:start -->
## Kvalita a bezpečnost

Zkontrolováno lokálně 2026-12-18 s Rustem 1.97.0 (stable):

- `cargo fmt --all --check` — prochází
- `cargo clippy --workspace --all-targets -- -D warnings` — prochází
- `cargo test --workspace` — prochází
- `cargo audit` — prochází (0 zranitelností), viz „Audit závislostí“ níže; Dependabot také týdně sleduje závislosti Cargo a GitHub Actions.

Kvalita stránky, změřená nástrojem Lighthouse 12.8.2 na `index.html` 2026-12-18 (emulace mobilního zařízení, omezené 4G, místní server bez komprese): **Výkon 97 · Přístupnost 100 · Doporučené postupy 100 · SEO 92**. Jediný neúspěšný audit je `robots-txt`: přísná CSP (`default-src 'none'`, bez `connect-src`) brání nástroji Lighthouse stáhnout `robots.txt`; CSP nebyla uvolněna kvůli zlepšení skóre. Stejná čísla zobrazuje dialog „Kvalita a bezpečnost“ aplikace (`index.html?calitate` nebo `#calitate`).

Zranitelnosti hlaste soukromě, viz [SECURITY.cs.md](SECURITY.cs.md).

## Audit závislostí

Zkontrolováno 2026-12-18 nástrojem `cargo audit` 0.23.0 proti databázi bezpečnostních upozornění RustSec (1662 upozornění, commit `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 zranitelností, 0 varování** (návratový kód 0).
- Naskenovány byly 2 crates: vlastní crates workspace `arbitru-core` a `arbitru-cli`. `Cargo.lock` neobsahuje žádné závislosti z crates.io ani z gitu, takže nebylo co aktualizovat (`cargo update` nebyl potřeba) a žádná větší aktualizace nečeká.
- Výsledek se týká pouze aktuálního `Cargo.lock`: spusťte `cargo audit -f Cargo.lock` znovu vždy, když se závislost přidá nebo aktualizuje.
<!-- fff:quality:end -->

## Licence

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledování a reklam. Pokud je projekt užitečný, můžete autora podpořit: https://buymeacoffee.com/echo.of.the.strings
