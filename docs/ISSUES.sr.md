# ARBITRU — првих десет задатака

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · **Српски** · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Направите их на GitHub-у помоћу `scripts/create-issues.sh OWNER/REPO`. Оставите коментар на issue-у да бисте га преузели.

1. **Специфицирајте `.arb` v0 формат (EBNF) у `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Заглавље (`game`, `board`, `players`), одељци `pieces`, `setup`, `moves`, `end`. Почните од онога што `parse_header` прихвата; укључите 3 разрађена примера (iks-oks, Connect Four, Gomoku).

2. **Парсер за декларације табле: grid, hex, graph** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Вратите типизовану `Board`; одбијте бесмислице уз бројеве редова.

3. **Примитиве кретања: leaper, rider, hopper — композабилне** — `help wanted`, `area:rules`
   Имплементирајте их као функције над `Board` уз јединичне тестове на малим таблама; без кода специфичног за игру.

4. **Игра као подаци: енглеска дама у `games/draughts.arb`** — `help wanted`, `area:games`
   Укључује обавезно хватање и вишеструко прескакање. Усаглашеност: perft вредности из објављеног извора (наведите га).

5. **Игра као подаци: Connect Four и Gomoku** — `good first issue`, `area:games`
   Две `.arb` датотеке плус perft/исход тестови. Изаберите једну, реците то у issue-у.

6. **Игра као подаци: шаховска варијанта (Los Alamos, Capablanca или Racing Kings)** — `help wanted`, `area:games`
   Потребне су дефиниције фигура, правила промоције и шаха само из датотеке са подацима. Наведите извор правила.

7. **Тест-оквир усаглашености: perft датотеке у `tests/perft/`** — `good first issue`, `tests`
   Мали TSV формат `position<TAB>depth<TAB>count` и тест-извршилац који пада уз читљив diff.

8. **Генерички MCTS играч (насумичне партије) над `Game`** — `help wanted`, `area:ai`
   RNG са семеном без спољних crate-ова за сада; победите насумичног играча ≥ 90% у iks-оксу и Connect Four-у.

9. **Скривене информације и случајност: мешања са семеном, коцке, делимични прикази** — `help wanted`, `area:rules`
   Пажљиво проширите trait (детерминизација). Прво белешка о дизајну, код након прегледа.

10. **WebAssembly изградња и playground страница за игре** — `help wanted`, `area:wasm`
   Изградња `wasm32-unknown-unknown`, статичка страница у `docs/demo/` за игру iks-окса против MCTS-а.
