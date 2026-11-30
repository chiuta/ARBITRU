# ARBITRU — первые десять задач

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · **Русский** · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Создайте их на GitHub командой `scripts/create-issues.sh OWNER/REPO`. Чтобы взять задачу, оставьте комментарий в задаче.

1. **Описать формат `.arb` v0 (EBNF) в `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Заголовок (`game`, `board`, `players`), разделы `pieces`, `setup`, `moves`, `end`. Начните с того, что принимает `parse_header`; приведите 3 разобранных примера (крестики-нолики, «Четыре в ряд», гомоку).

2. **Парсер объявлений доски: сетка, гексагональная, граф** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Возвращать типизированный `Board`; бессмыслицу отклонять с номерами строк.

3. **Примитивы перемещения: leaper, rider, hopper — комбинируемые** — `help wanted`, `area:rules`
   Реализуйте их как функции над `Board` с модульными тестами на малых досках; никакого кода, специфичного для игры.

4. **Игра как данные: английские шашки в `games/draughts.arb`** — `help wanted`, `area:games`
   Включая обязательное взятие и множественный прыжок. Соответствие: значения perft из опубликованного источника (сошлитесь на него).

5. **Игра как данные: «Четыре в ряд» и гомоку** — `good first issue`, `area:games`
   Два файла `.arb` плюс тесты perft/исхода. Выберите один и сообщите об этом в задаче.

6. **Игра как данные: шахматный вариант (Лос-Аламос, Капабланка или Racing Kings)** — `help wanted`, `area:games`
   Определения фигур, превращение и правила шаха — только из файла данных. Сошлитесь на источник правил.

7. **Испытательный стенд соответствия: файлы perft в `tests/perft/`** — `good first issue`, `tests`
   Крошечный формат TSV `position<TAB>depth<TAB>count` и запускатель тестов, который падает с читаемым diff.

8. **Универсальный игрок MCTS (случайные розыгрыши) поверх `Game`** — `help wanted`, `area:ai`
   Генератор случайных чисел с зерном, пока без внешних крейтов; обыгрывать случайного игрока ≥ 90 % в крестики-нолики и «Четыре в ряд».

9. **Скрытая информация и случайность: перетасовки с зерном, кости, частичные обзоры** — `help wanted`, `area:rules`
   Аккуратно расширьте трейт (детерминизация). Сначала записка о проектировании, код — после рецензии.

10. **Сборка WebAssembly и страница-песочница для игр** — `help wanted`, `area:wasm`
   Сборка `wasm32-unknown-unknown`, статическая страница в `docs/demo/`, где можно сыграть в крестики-нолики против MCTS.
