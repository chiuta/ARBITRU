# ARBITRU — Универзален мотор на правила за игри на табла, карти, коцки и загатки, со декларативен јазик на правила.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последно ажурирање: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Состојба

Раен костур (пред-алфа): работниот простор (workspace) се гради, а тестовите поминуваат во CI. Секоја планирана функција е отворена задача во `docs/issues/`.

## Планиран опфат

- Декларативен формат на правила `.arb` (v0, наведен во EBNF) и парсер за мрежести, шестоаголни и графовски табли.
- Составливи примитиви на движење: скокач (leaper), јавач (rider) и прескокнувач (hopper).
- Игри како податоци: англиска дама, Connect Four, Gomoku и шаховска варијанта (Los Alamos, Capablanca или Racing Kings).
- Рамка за проверка на сообразност врз основа на perft датотеки и општ играч со пребарување на дрво Монте Карло.
- Скриени информации и случајност (мешања со семе, коцки, делумни прикази) и страница-игралиште во WebAssembly.

Ништо од ова сѐ уште не е имплементирано: секоја ставка е отворена задача во `docs/issues/`.

## Градење и тестирање

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Придонес

Прочитајте го `CONTRIBUTING.md`, изберете задача означена со `good first issue` од `docs/issues/` и отворете pull request. Ниеден придонес не е премал: се брои ред во табела, тест или превод.

## Независна имплементација

Напишано според јавни спецификации и учебници; не се копира изворен код на трети страни (видете `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддршка

Без трговија (trade-free): без следење, без реклами. Ако ви е корисно, можете да го поддржите авторот: https://buymeacoffee.com/echo.of.the.strings
