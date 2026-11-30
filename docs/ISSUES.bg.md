# ARBITRU — първите десет задачи

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · **Български** · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Създайте ги в GitHub с `scripts/create-issues.sh OWNER/REPO`. Коментирайте задача, за да я поемете.

1. **Специфицирайте формата `.arb` v0 (EBNF) в `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Заглавна част (`game`, `board`, `players`), раздели `pieces`, `setup`, `moves`, `end`. Започнете от това, което приема `parse_header`; включете 3 разработени примера (морски шах, Connect Four, Gomoku).

2. **Парсер за декларации на дъска: решетка, шестоъгълна, граф** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Връщайте типизиран `Board`; отхвърляйте безсмислици с номера на редове.

3. **Примитиви за движение: leaper, rider, hopper — композируеми** — `help wanted`, `area:rules`
   Реализирайте ги като функции над `Board` с единични тестове върху малки дъски; без код, специфичен за игра.

4. **Игра като данни: английска дама в `games/draughts.arb`** — `help wanted`, `area:games`
   Включва задължително вземане и многократно прескачане. Съответствие: perft стойности от публикуван източник (посочете го).

5. **Игра като данни: Connect Four и Gomoku** — `good first issue`, `area:games`
   Два файла `.arb` плюс perft/резултатни тестове. Изберете едната и го напишете в задачата.

6. **Игра като данни: шахматен вариант (Los Alamos, Capablanca или Racing Kings)** — `help wanted`, `area:games`
   Изисква дефиниции на фигурите, правила за промоция и шах само от файла с данни. Посочете източника на правилата.

7. **Тестова рамка за съответствие: perft файлове в `tests/perft/`** — `good first issue`, `tests`
   Малък TSV формат `position<TAB>depth<TAB>count` и тестов изпълнител, който се проваля с четлива разлика.

8. **Общ MCTS играч (случайни симулации) върху `Game`** — `help wanted`, `area:ai`
   Генератор на случайни числа със семе без външни библиотеки засега; побеждава случаен играч в ≥ 90% от случаите при морски шах и Connect Four.

9. **Скрита информация и случайност: разбърквания със семе, зарове, частични гледни точки** — `help wanted`, `area:rules`
   Разширете внимателно trait-а (детерминизация). Първо бележка за дизайна, кодът – след рецензия.

10. **Компилация за WebAssembly и страница-площадка за игрите** — `help wanted`, `area:wasm`
   Компилация за `wasm32-unknown-unknown`, статична страница в `docs/demo/` за игра на морски шах срещу MCTS.
