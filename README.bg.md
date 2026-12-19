# ARBITRU — Универсален двигател за правила за настолни игри, игри с карти, игри със зарове и главоблъсканици, с декларативен език за правила.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Версия: 0.1.0-alpha.1 · Последна актуализация: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Състояние

Ранен скелет (pre-alpha): работното пространство (workspace) се компилира, а тестовете минават в CI. Всяка планирана функционалност е отворена задача в `docs/issues/`.

## Планиран обхват

- Декларативен формат за правила `.arb` (v0, описан в EBNF) и парсер за дъски с мрежа, шестоъгълни дъски и дъски-графи.
- Съставяеми примитиви за движение: leaper, rider и hopper.
- Игри като данни: английска дама, „Свържи четири“, гомоку и вариант на шаха (Лос Аламос, Капабланка или Racing Kings).
- Набор за проверка на съответствието, базиран на perft файлове, и универсален играч с търсене в дървото на Монте Карло.
- Скрита информация и случайност (разбъркване със seed, зарове, частични гледни точки) и страница-площадка на WebAssembly.

Нищо от това още не е реализирано: всеки пункт е отворена задача в `docs/issues/`.

## Компилиране и тестване

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Как да допринесете

Прочетете `CONTRIBUTING.md`, изберете задача с етикет `good first issue` от `docs/issues/` и отворете pull request. Никой принос не е твърде малък: ред в таблица, тест или превод също се броят.

## Независима реализация

Написано въз основа на публични спецификации и учебници; не е копиран чужд изходен код (вж. `CLEANROOM.md`).

<!-- fff:quality:start -->
## Качество и сигурност

Проверено локално на 2026-12-18 с Rust 1.97.0 (stable):

- `cargo fmt --all --check` — минава
- `cargo clippy --workspace --all-targets -- -D warnings` — минава
- `cargo test --workspace` — минава
- `cargo audit` — минава (0 уязвимости), вижте „Одит на зависимостите“ по-долу; Dependabot също следи седмично зависимостите на Cargo и GitHub Actions.

Качество на страницата, измерено с Lighthouse 12.8.2 върху `index.html` на 2026-12-18 (мобилна емулация, ограничен 4G, локален сървър без компресия): **Производителност 97 · Достъпност 100 · Най-добри практики 100 · SEO 92**. Единственият неуспешен одит е `robots-txt`: строгата CSP (`default-src 'none'`, без `connect-src`) не позволява на Lighthouse да изтегли `robots.txt`; CSP не е смекчавана, за да се подобри оценката. Същите числа се показват в диалога „Качество и сигурност“ на приложението (`index.html?calitate` или `#calitate`).

Докладвайте уязвимости насаме, вижте [SECURITY.bg.md](SECURITY.bg.md).

## Одит на зависимостите

Проверено на 2026-12-18 с `cargo audit` 0.23.0 спрямо базата данни за уведомления на RustSec (1662 уведомления, комит `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 уязвимости, 0 предупреждения** (изходен код 0).
- Сканирани са 2 крейта: собствените крейтове на работното пространство `arbitru-core` и `arbitru-cli`. `Cargo.lock` не съдържа зависимости от crates.io или git, затова нямаше какво да се обновява (`cargo update` не беше необходим) и няма предстоящо голямо обновяване.
- Резултатът се отнася само за текущия `Cargo.lock`: стартирайте отново `cargo audit -f Cargo.lock` всеки път, когато се добавя или обновява зависимост.
<!-- fff:quality:end -->

## Лиценз

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подкрепа

Trade-free: без проследяване и реклами. Ако проектът е полезен, можете да подкрепите автора: https://buymeacoffee.com/echo.of.the.strings
