# ARBITRU — Универсальный движок правил для настольных и карточных игр, игр в кости и головоломок с декларативным языком правил.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Версия: 0.1.0-alpha.1 · Последнее обновление: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Статус

Ранний каркас (pre-alpha): рабочее пространство (workspace) собирается, а тесты проходят в CI. Каждая запланированная функция — открытая задача в `docs/issues/`.

## Планируемый охват

- Декларативный формат правил `.arb` (v0, описан в EBNF) и парсер для клеточных, гексагональных и графовых досок.
- Составные примитивы перемещения: leaper, rider и hopper.
- Игры как данные: английские шашки, «Четыре в ряд», гомоку и вариант шахмат (Лос-Аламос, Капабланка или Racing Kings).
- Набор проверки соответствия на основе файлов perft и универсальный игрок на основе поиска по дереву Монте-Карло.
- Скрытая информация и случайность (перемешивание с seed, кости, частичные представления) и страница-песочница на WebAssembly.

Ничто из этого пока не реализовано: каждый пункт — открытая задача в `docs/issues/`.

## Сборка и тесты

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Как участвовать

Прочитайте `CONTRIBUTING.md`, выберите задачу с меткой `good first issue` в `docs/issues/` и откройте pull request. Ни один вклад не бывает слишком малым: строка в таблице, тест или перевод — всё засчитывается.

## Независимая реализация

Написано на основе открытых спецификаций и учебников; сторонний исходный код не копировался (см. `CLEANROOM.md`).

<!-- fff:quality:start -->
## Качество и безопасность

Проверено локально 2026-12-18 с Rust 1.97.0 (stable):

- `cargo fmt --all --check` — проходит
- `cargo clippy --workspace --all-targets -- -D warnings` — проходит
- `cargo test --workspace` — проходит
- `cargo audit` — проходит (0 уязвимостей), см. «Аудит зависимостей» ниже; Dependabot также еженедельно следит за зависимостями Cargo и GitHub Actions.

Качество страницы, измеренное с помощью Lighthouse 12.8.2 на `index.html` 2026-12-18 (эмуляция мобильного устройства, ограниченный 4G, локальный сервер без сжатия): **Производительность 97 · Доступность 100 · Лучшие практики 100 · SEO 92**. Единственный непройденный аудит — `robots-txt`: строгая CSP (`default-src 'none'`, без `connect-src`) не позволяет Lighthouse загрузить `robots.txt`; CSP не ослабляли ради повышения оценки. Те же числа показаны в диалоге «Качество и безопасность» приложения (`index.html?calitate` или `#calitate`).

О найденных уязвимостях сообщайте в частном порядке, см. [SECURITY.ru.md](SECURITY.ru.md).

## Аудит зависимостей

Проверено 2026-12-18 с помощью `cargo audit` 0.23.0 по базе уведомлений RustSec (1662 уведомления, коммит `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 уязвимостей, 0 предупреждений** (код завершения 0).
- Просканировано 2 крейта: собственные крейты рабочего пространства `arbitru-core` и `arbitru-cli`. `Cargo.lock` не содержит зависимостей из crates.io или git, поэтому обновлять было нечего (`cargo update` не потребовался) и крупных обновлений не ожидается.
- Результат относится только к текущему `Cargo.lock`: запускайте `cargo audit -f Cargo.lock` повторно всякий раз, когда добавляется или обновляется зависимость.
<!-- fff:quality:end -->

## Лицензия

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддержка

Trade-free: без слежки и рекламы. Если проект полезен, вы можете поддержать автора: https://buymeacoffee.com/echo.of.the.strings
