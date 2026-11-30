# ARBITRU — перші десять завдань

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · **Українська** · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Створіть їх на GitHub за допомогою `scripts/create-issues.sh OWNER/REPO`. Щоб узяти завдання, залиште коментар до issue.

1. **Специфікувати формат `.arb` v0 (EBNF) у `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Заголовок (`game`, `board`, `players`), розділи `pieces`, `setup`, `moves`, `end`. Почніть із того, що приймає `parse_header`; додайте 3 розібрані приклади (хрестики-нулики, «Чотири в ряд», Гомоку).

2. **Парсер оголошень дошки: сітка, гекс, граф** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Повертайте типізований `Board`; відхиляйте нісенітницю з номерами рядків.

3. **Примітиви руху: leaper, rider, hopper — компонованість** — `help wanted`, `area:rules`
   Реалізуйте їх як функції над `Board` з модульними тестами на малих дошках; жодного коду, специфічного для гри.

4. **Гра як дані: англійські шашки в `games/draughts.arb`** — `help wanted`, `area:games`
   Включає обов'язкове взяття та множинні стрибки. Відповідність: значення perft з опублікованого джерела (вкажіть його).

5. **Гра як дані: «Чотири в ряд» і Гомоку** — `good first issue`, `area:games`
   Два файли `.arb` плюс тести perft/результатів. Виберіть одну гру й напишіть про це в issue.

6. **Гра як дані: шаховий варіант (Лос-Аламос, Капабланка або Racing Kings)** — `help wanted`, `area:games`
   Потрібні визначення фігур, правила перетворення та шаха лише з файлу даних. Вкажіть джерело правил.

7. **Набір перевірок відповідності: файли perft у `tests/perft/`** — `good first issue`, `tests`
   Крихітний формат TSV `position<TAB>depth<TAB>count` і виконавець тестів, що завершується з читабельним diff.

8. **Універсальний гравець MCTS (випадкові програвання) над `Game`** — `help wanted`, `area:ai`
   Генератор випадкових чисел із зерном без зовнішніх крейтів поки що; перемагати випадкового гравця ≥ 90 % у хрестиках-нуликах і «Чотири в ряд».

9. **Прихована інформація та випадковість: перемішування із зерном, кубики, часткові подання** — `help wanted`, `area:rules`
   Обережно розширте трейт (детермінізація). Спершу — нотатка про дизайн, код після рецензії.

10. **Збірка WebAssembly і сторінка-пісочниця для ігор** — `help wanted`, `area:wasm`
   Збірка `wasm32-unknown-unknown`, статична сторінка в `docs/demo/`, щоб грати в хрестики-нулики проти MCTS.
