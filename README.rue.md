# ARBITRU — Універзални мотор правилох за друштвени, карташи, коцкаши и главоломни игри з декларативним язиком правилох.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзия: 0.1.0-alpha.1 · Остатня актуализация: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Статус

Рани скелет (пре-алфа): роботни простор (workspace) ше будує и тести у CI преходза. Кажда планована функция є отворени задаток у `docs/issues/`.

## Планована обсяг

- Декларативни формат правилох `.arb` (v0, описани у EBNF) и парсер за мрежови, шестоуглови и графови таблї.
- Складаце примитиви рушаня: скакач (leaper), єздец (rider) и преганяч (hopper).
- Игри як податки: англиска дама, Connect Four, Gomoku и шахови варіянт (Los Alamos, Capablanca або Racing Kings).
- Тестовни рамик згодносци на основи файлох perft и ґенерични грач з пошуковаком у древе Монте Карло.
- Скрита информация и припадок (замишанє зоз зарном, коцки, части погляди) и сторка-майдан у WebAssembly.

Нич з того ище нє реализоване: кажда точка є отворени задаток у `docs/issues/`.

## Будованє и тестованє

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Участь

Прочитайце `CONTRIBUTING.md`, виберице задаток з означеньом `good first issue` з `docs/issues/` и отвориц pull request. Никаки приспевок нє є премали: ряд табелї, тест або превод тиж ше числи.

## Независна реализация

Написане по явних спецификацийох и учебнїкох; нїяки зводни код третих особох нє ше копирує (позрице `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подпера

Без торговини (trade-free): без праценя, без реклами. Єли вам є то хасновите, можеце подперц автора: https://buymeacoffee.com/echo.of.the.strings
