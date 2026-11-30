# ARBITRU — првите десет задачи

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · **Македонски** · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Создајте ги на GitHub со `scripts/create-issues.sh OWNER/REPO`. Коментирајте на задачата за да ја преземете.

1. **Наведете го форматот `.arb` v0 (EBNF) во `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Заглавие (`game`, `board`, `players`), делови `pieces`, `setup`, `moves`, `end`. Почнете од она што го прифаќа `parse_header`; вклучете 3 разработени примери (икс-окс, Четири в ред, Gomoku).

2. **Парсер за декларации на табла: мрежа, хекс, граф** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Вратете типизиран `Board`; одбијте бесмислици со броеви на редови.

3. **Примитиви за движење: leaper, rider, hopper — комбинирливи** — `help wanted`, `area:rules`
   Имплементирајте ги како функции врз `Board` со единечни тестови на мали табли; без код специфичен за игра.

4. **Игра како податоци: англиска дама во `games/draughts.arb`** — `help wanted`, `area:games`
   Вклучува задолжително земање и повеќекратно прескокнување. Усогласеност: perft-вредности од објавен извор (наведете го).

5. **Игра како податоци: Четири в ред и Gomoku** — `good first issue`, `area:games`
   Две `.arb` датотеки плус perft/исход тестови. Изберете една и кажете го тоа во задачата.

6. **Игра како податоци: шаховска варијанта (Los Alamos, Capablanca или Racing Kings)** — `help wanted`, `area:games`
   Бара дефиниции на фигури, промоција и правила за шах само од датотеката со податоци. Наведете го изворот на правилата.

7. **Систем за проверка на усогласеност: perft-датотеки под `tests/perft/`** — `good first issue`, `tests`
   Мал TSV-формат `position<TAB>depth<TAB>count` и извршувач на тестови што паѓа со читлива разлика.

8. **Генерички MCTS-играч (случајни партии) врз `Game`** — `help wanted`, `area:ai`
   RNG со seed без надворешни crate-ови засега; победете случаен играч ≥ 90 % во икс-окс и Четири в ред.

9. **Скриени информации и случајност: измешување со seed, коцки, делумни погледи** — `help wanted`, `area:rules`
   Внимателно проширете го trait-от (детерминизација). Прво белешка за дизајнот, код по рецензија.

10. **WebAssembly-изградба и страница-игралиште за игрите** — `help wanted`, `area:wasm`
   Изградба за `wasm32-unknown-unknown`, статична страница под `docs/demo/` за играње икс-окс против MCTS.
