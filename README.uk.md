# ARBITRU — Універсальний рушій правил для настільних і карткових ігор, ігор у кості та головоломок із декларативною мовою правил.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Версія: 0.1.0-alpha.1 · Останнє оновлення: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Стан

Ранній каркас (pre-alpha): робочий простір (workspace) збирається, а тести проходять у CI. Кожна запланована функція — відкрите завдання в `docs/issues/`.

## Запланований обсяг

- Декларативний формат правил `.arb` (v0, специфікований в EBNF) і парсер для дошок-сіток, гексагональних дошок і дошок-графів.
- Композовані примітиви руху: leaper, rider і hopper.
- Ігри як дані: англійські шашки, «Чотири в ряд», Ґомоку і шаховий варіант (Лос-Аламос, Капабланка або Racing Kings).
- Набір перевірки відповідності на основі файлів perft і універсальний гравець на основі пошуку по дереву Монте-Карло.
- Прихована інформація та випадковість (тасування з seed, кості, часткові подання) і сторінка-пісочниця на WebAssembly.

Жоден із цих пунктів ще не реалізований: кожен — відкрите завдання в `docs/issues/`.

## Збирання й тестування

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Як долучитися

Прочитайте `CONTRIBUTING.md`, виберіть завдання з позначкою `good first issue` у `docs/issues/` і відкрийте pull request. Жоден внесок не буває надто малим: рядок у таблиці, тест чи переклад — усе враховується.

## Незалежна реалізація

Написано на основі публічних специфікацій і підручників; стороннього вихідного коду не копіювали (див. `CLEANROOM.md`).

<!-- fff:quality:start -->
## Якість і безпека

Перевірено локально 2026-12-18 з Rust 1.97.0 (stable):

- `cargo fmt --all --check` — проходить
- `cargo clippy --workspace --all-targets -- -D warnings` — проходить
- `cargo test --workspace` — проходить
- `cargo audit` — проходить (0 вразливостей), див. «Аудит залежностей» нижче; Dependabot також щотижня стежить за залежностями Cargo і GitHub Actions.

Якість сторінки, виміряна за допомогою Lighthouse 12.8.2 на `index.html` 2026-12-18 (емуляція мобільного пристрою, обмежений 4G, локальний сервер без стиснення): **Продуктивність 97 · Доступність 100 · Найкращі практики 100 · SEO 92**. Єдиний невдалий аудит — `robots-txt`: сувора CSP (`default-src 'none'`, без `connect-src`) не дає Lighthouse завантажити `robots.txt`; CSP не послаблювали, щоб покращити оцінку. Ті самі числа показано в діалозі «Якість і безпека» застосунку (`index.html?calitate` або `#calitate`).

Про вразливості повідомляйте приватно, див. [SECURITY.uk.md](SECURITY.uk.md).

## Аудит залежностей

Перевірено 2026-12-18 за допомогою `cargo audit` 0.23.0 за базою повідомлень RustSec (1662 повідомлення, коміт `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 вразливостей, 0 попереджень** (код завершення 0).
- Проскановано 2 крейти: власні крейти робочого простору `arbitru-core` і `arbitru-cli`. `Cargo.lock` не містить залежностей із crates.io чи git, тому оновлювати не було чого (`cargo update` не знадобився) і великих оновлень не очікується.
- Результат стосується лише поточного `Cargo.lock`: запускайте `cargo audit -f Cargo.lock` повторно щоразу, коли додається чи оновлюється залежність.
<!-- fff:quality:end -->

## Ліцензія

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Підтримка

Trade-free: без стеження й реклами. Якщо проєкт корисний, ви можете підтримати автора: https://buymeacoffee.com/echo.of.the.strings
