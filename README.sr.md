# ARBITRU — Универзални механизам правила за игре на табли, карташке игре, игре са коцкицама и слагалице, са декларативним језиком правила.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Верзија: 0.1.0-alpha.1 · Последње ажурирање: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Стање

Рани костур (pre-alpha): радни простор (workspace) се успешно гради, а тестови пролазе у CI-у. Свака планирана функција је отворен задатак у `docs/issues/`.

## Планирани обим

- Декларативни формат правила `.arb` (v0, специфициран у EBNF-у) и парсер за табле са мрежом, хексагоналне табле и табле у облику графа.
- Компонибилни примитиви кретања: leaper, rider и hopper.
- Игре као подаци: енглеска дама, „Четири у низу“, гомоку и шаховска варијанта (Лос Аламос, Капабланка или Racing Kings).
- Оквир за проверу усклађености заснован на perft датотекама и општи играч заснован на претрази стабла методом Монте Карло.
- Скривене информације и случајност (мешање са seed-ом, коцке, делимични прикази) и страница-игралиште на WebAssembly-ју.

Ништа од овога још није имплементирано: свака ставка је отворен задатак у `docs/issues/`.

## Изградња и тестирање

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Како допринети

Прочитајте `CONTRIBUTING.md`, изаберите задатак са ознаком `good first issue` у `docs/issues/` и отворите pull request. Ниједан допринос није премали: ред у табели, тест или превод такође се рачуна.

## Независна имплементација

Написано на основу јавних спецификација и уџбеника; ниједан туђи изворни код није копиран (видите `CLEANROOM.md`).

<!-- fff:quality:start -->
## Квалитет и безбедност

Локално проверено 2026-12-18 са Rust 1.97.0 (stable):

- `cargo fmt --all --check` — пролази
- `cargo clippy --workspace --all-targets -- -D warnings` — пролази
- `cargo test --workspace` — пролази
- `cargo audit` — пролази (0 рањивости), видите „Ревизија зависности“ испод; Dependabot такође недељно прати зависности за Cargo и GitHub Actions.

Квалитет странице, измерен алатом Lighthouse 12.8.2 на `index.html` 2026-12-18 (емулација мобилног уређаја, ограничен 4G, локални сервер без компресије): **Перформансе 97 · Приступачност 100 · Најбоље праксе 100 · SEO 92**. Једина неуспела провера је `robots-txt`: строга CSP (`default-src 'none'`, без `connect-src`) не дозвољава алату Lighthouse да преузме `robots.txt`; CSP није ублажавана да би се поправила оцена. Исти бројеви приказани су у дијалогу „Квалитет и безбедност“ апликације (`index.html?calitate` или `#calitate`).

Рањивости пријављујте приватно, видите [SECURITY.sr.md](SECURITY.sr.md).

## Ревизија зависности

Проверено 2026-12-18 алатом `cargo audit` 0.23.0 према бази безбедносних саопштења RustSec (1662 саопштења, комит `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 рањивости, 0 упозорења** (излазни код 0).
- Скенирана су 2 крејта: сопствени крејтови радног простора `arbitru-core` и `arbitru-cli`. `Cargo.lock` не садржи зависности са crates.io или git-а, па није било шта да се ажурира (`cargo update` није био потребан) и нема најављеног великог ажурирања.
- Резултат се односи само на тренутни `Cargo.lock`: поново покрените `cargo audit -f Cargo.lock` кад год се зависност дода или ажурира.
<!-- fff:quality:end -->

## Лиценца

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подршка

Trade-free: без праћења и реклама. Ако је пројекат користан, можете подржати аутора: https://buymeacoffee.com/echo.of.the.strings
