# ARBITRU — Универзален мотор за правила за игри на табла, картички игри, игри со коцки и сложувалки, со декларативен јазик за правила.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Верзија: 0.1.0-alpha.1 · Последно ажурирање: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Состојба

Рана скелетна верзија (pre-alpha): работниот простор (workspace) се гради, а тестовите поминуваат во CI. Секоја планирана функција е отворена задача во `docs/issues/`.

## Планиран опфат

- Декларативен формат на правила `.arb` (v0, специфициран во EBNF) и парсер за табли со мрежа, хексагонални табли и табли во облик на граф.
- Составливи примитиви за движење: leaper, rider и hopper.
- Игри како податоци: англиска дама, „Четири во низа“, гомоку и шаховска варијанта (Лос Аламос, Капабланка или Racing Kings).
- Рамка за проверка на усогласеноста заснована на perft датотеки и општ играч заснован на пребарување на дрво по методот Монте Карло.
- Скриени информации и случајност (мешање со seed, коцки, делумни прикази) и страница-игралиште на WebAssembly.

Ништо од ова сѐ уште не е имплементирано: секоја ставка е отворена задача во `docs/issues/`.

## Градење и тестирање

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Како да придонесете

Прочитајте го `CONTRIBUTING.md`, изберете задача со ознака `good first issue` од `docs/issues/` и отворете pull request. Ниеден придонес не е премал: ред во табела, тест или превод исто така се бројат.

## Независна имплементација

Напишано врз основа на јавни спецификации и учебници; не е копиран туѓ изворен код (видете `CLEANROOM.md`).

<!-- fff:quality:start -->
## Квалитет и безбедност

Проверено локално на 2026-12-18 со Rust 1.97.0 (stable):

- `cargo fmt --all --check` — поминува
- `cargo clippy --workspace --all-targets -- -D warnings` — поминува
- `cargo test --workspace` — поминува
- `cargo audit` — поминува (0 ранливости), видете „Ревизија на зависностите“ подолу; Dependabot исто така неделно ги следи зависностите на Cargo и GitHub Actions.

Квалитет на страницата, измерен со Lighthouse 12.8.2 на `index.html` на 2026-12-18 (мобилна емулација, ограничен 4G, локален сервер без компресија): **Перформанси 97 · Пристапност 100 · Најдобри практики 100 · SEO 92**. Единствената неуспешна проверка е `robots-txt`: строгата CSP (`default-src 'none'`, без `connect-src`) не му дозволува на Lighthouse да го преземе `robots.txt`; CSP не е олабавена за да се подобри оценката. Истите броеви се прикажани во дијалогот „Квалитет и безбедност“ на апликацијата (`index.html?calitate` или `#calitate`).

Ранливостите пријавувајте ги приватно, видете [SECURITY.mk.md](SECURITY.mk.md).

## Ревизија на зависностите

Проверено на 2026-12-18 со `cargo audit` 0.23.0 според базата на безбедносни известувања RustSec (1662 известувања, комит `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 ранливости, 0 предупредувања** (излезен код 0).
- Скенирани се 2 крејта: сопствените крејтови на работниот простор `arbitru-core` и `arbitru-cli`. `Cargo.lock` не содржи зависности од crates.io или git, па немаше што да се ажурира (`cargo update` не беше потребен) и не се очекува големо ажурирање.
- Резултатот се однесува само на тековниот `Cargo.lock`: повторно извршете `cargo audit -f Cargo.lock` секогаш кога ќе се додаде или ажурира зависност.
<!-- fff:quality:end -->

## Лиценца

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддршка

Trade-free: без следење и реклами. Ако проектот е корисен, можете да го поддржите авторот: https://buymeacoffee.com/echo.of.the.strings
