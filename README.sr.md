# ARBITRU — Универзални механизам правила за друштвене, карташке игре, игре са коцкама и слагалице, са декларативним језиком правила.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последње ажурирање: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Стање

Рани костур (пре-алфа): радни простор (workspace) се гради, а тестови пролазе у CI-ју. Свака планирана функција је отворен задатак у `docs/issues/`.

## Планирани обим

- Декларативни формат правила `.arb` (v0, наведен у EBNF-у) и парсер за мрежасте, хексагоналне и графовске табле.
- Компоновани примитиви кретања: скакач (leaper), јахач (rider) и прескакач (hopper).
- Игре као подаци: енглеска дама, Connect Four, Gomoku и шаховска варијанта (Los Alamos, Capablanca или Racing Kings).
- Оквир за проверу усаглашености заснован на perft датотекама и општи играч са претраживањем стабла Монте Карло.
- Скривене информације и случајност (мешања са семеном, коцке, делимични прикази) и страница-игралиште у WebAssembly-ју.

Ништа од овога још није имплементирано: свака ставка је отворен задатак у `docs/issues/`.

## Изградња и тестирање

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Допринос

Прочитајте `CONTRIBUTING.md`, изаберите задатак са ознаком `good first issue` из `docs/issues/` и отворите pull request. Ниједан допринос није премали: рачуна се ред табеле, тест или превод.

## Независна имплементација

Написано према јавним спецификацијама и уџбеницима; не копира се никакав изворни код трећих страна (в. `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подршка

Без трговине (trade-free): без праћења, без реклама. Ако вам је корисно, можете подржати аутора: https://buymeacoffee.com/echo.of.the.strings
