# ARBITRU — Универсальный движок правил для настольных, карточных, костяных игр и головоломок с декларативным языком правил.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последнее обновление: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Состояние

Ранний каркас (пре-альфа): рабочее пространство (workspace) собирается, а тесты в CI проходят. Каждая запланированная функция является открытой задачей в `docs/issues/`.

## Запланированный объём

- Декларативный формат правил `.arb` (v0, описан в EBNF) и парсер для сеточных, гексагональных и графовых досок.
- Компонуемые примитивы движения: прыгун (leaper), всадник (rider) и перепрыгиватель (hopper).
- Игры как данные: английские шашки, Connect Four, Gomoku и шахматный вариант (Los Alamos, Capablanca или Racing Kings).
- Набор проверки соответствия на основе файлов perft и универсальный игрок с поиском по дереву Монте-Карло.
- Скрытая информация и случайность (перемешивания с начальным значением, кости, частичные представления) и страница-песочница на WebAssembly.

Ничего из этого пока не реализовано: каждый пункт является открытой задачей в `docs/issues/`.

## Сборка и тесты

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Участие

Прочитайте `CONTRIBUTING.md`, выберите задачу с меткой `good first issue` из `docs/issues/` и откройте pull request. Никакой вклад не слишком мал: засчитывается строка таблицы, тест или перевод.

## Независимая реализация

Написано по открытым спецификациям и учебникам; никакой сторонний исходный код не копируется (см. `CLEANROOM.md`).

## Лицензия

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддержка

Без торговли (trade-free): без слежки, без рекламы. Если это полезно, вы можете поддержать автора: https://buymeacoffee.com/echo.of.the.strings
