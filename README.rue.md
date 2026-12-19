# ARBITRU — Універсалный двигун правил про дошковы гры, картовы гры, гры з кістками і головоломкы з декларатівным языком правил.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Версія: 0.1.0-alpha.1 · Остатня актуалізація: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Стан

Раннїй каркас (pre-alpha): workspace ся збудує, а тесты проходять у CI. Вшыткы плановані функції суть отворены задачі в `docs/issues/`.

## Планованый обсяг

- Декларатівный формат правил `.arb` (v0, описаный в EBNF) і парсер про дошкы-сітї, гексаґональны дошкы і дошкы-ґрафы.
- Композовательны примітівы руху: leaper, rider і hopper.
- Гры як дата: английскы шашкы, Connect Four, гомоку і шаховый варіант (Лос-Аламос, Капабланка або Racing Kings).
- Набор про перевіркы згодности на основі файлів perft і універсалный гравець на основі пошуку по дереві Монте-Карло.
- Скрыта інформація і випадковость (мішаня зо seed, кістки, частичны выгляды) і сторінка-пісочниця на WebAssembly.

Ничого з того ще не є реалізоване: кажда позіція є отворена задача в `docs/issues/`.

## Збудованя і тестованя

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Участь

Прочитайте `CONTRIBUTING.md`, выберьте задачу з познаком `good first issue` з `docs/issues/` і отворьте pull request. Жаден внесок не є замалый: рядок у таблічцї, тест або переклад теж ся ліча.

## Незалежна реалізація

Написане на основі публічных специфікацій і підручників; жаден чужый вихідный код не быв скопірованый (див. `CLEANROOM.md`).

<!-- fff:quality:start -->
## Якость і безпечность

Перевірене локално 2026-12-18 з Rust 1.97.0 (stable):

- `cargo fmt --all --check` — проходить
- `cargo clippy --workspace --all-targets -- -D warnings` — проходить
- `cargo test --workspace` — проходить
- `cargo audit` — проходить (0 уразливостей), див. «Аудіт залежностей» нижше; Dependabot тыж щотыждня слїдує залежности Cargo і GitHub Actions.

Якость сторінкы, змеряна з Lighthouse 12.8.2 на `index.html` 2026-12-18 (мобілна емуляція, обмеджене 4G, локалный сервер без стискованя): **Выконность 97 · Приступность 100 · Найлїпшы практікы 100 · SEO 92**. Едина неуспішна перевірка — `robots-txt`: острый CSP (`default-src 'none'`, без `connect-src`) не дозволяє Lighthouse загрузити `robots.txt`; CSP не быв ослабленый про ліпшу оцінку. Ты самы чісла суть у діалозї «Якость і безпечность» в додатку (`index.html?calitate` або `#calitate`).

О уразливостях звітуйте приватно, див. [SECURITY.rue.md](SECURITY.rue.md).

## Аудіт залежностей

Перевірене 2026-12-18 з `cargo audit` 0.23.0 проти базы RustSec (1662 повідомлїня, коміт `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 уразливостей, 0 попередженя** (код завершеня 0).
- Просканованы 2 крейты: властны крейты workspace `arbitru-core` і `arbitru-cli`. `Cargo.lock` не містить залежности з crates.io або git, тому не было што оновляти (`cargo update` не быв потребный) і великого оновленя не очікуєме.
- Результат ся односить лем на теперішній `Cargo.lock`: запустьте `cargo audit -f Cargo.lock` знову кажды раз, коли ся додає або оновлює залежность.
<!-- fff:quality:end -->

## Ліцензія

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Підтримка

Trade-free: без слїджіня і рекламы. Кедь то є про вас хосенне, можете підпоровати автора: https://buymeacoffee.com/echo.of.the.strings
