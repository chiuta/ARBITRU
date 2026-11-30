# ARBITRU — першых десец задачох

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · **Русиньскый язык** · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Створце їх на GitHub зоз `scripts/create-issues.sh OWNER/REPO`. Жебы сте задачу взали на себе, напишце коментар при нєй.

1. **Специфікуй формат `.arb` v0 (EBNF) у `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Заглавє (`game`, `board`, `players`), секциї `pieces`, `setup`, `moves`, `end`. Почни од того, цо приймає `parse_header`; включ 3 розроблєни приклади (крижик-кружик, Connect Four, Gomoku).

2. **Парсер деклараций таблї: мрежа, шестобок, ґраф** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Врац типизовану `Board`; безсмислене одбий зоз числом ряду.

3. **Примитиви рушаня: leaper, rider, hopper — комбиновані** — `help wanted`, `area:rules`
   Імплементуй їх як функциї над `Board` зоз унит-тестами на малих таблях; без кôду специфичного за ґру.

4. **Ґра як даты: анґлиски дамбрет у `games/draughts.arb`** — `help wanted`, `area:games`
   Включує обовязково бране и многоскоки. Конформитет: perft вредносци з обявеного жридла (наведзце го).

5. **Ґра як даты: Connect Four и Gomoku** — `good first issue`, `area:games`
   Дзве `.arb` датотеки плюс perft/исход тести. Вибери єдну и напиши то до задачи.

6. **Ґра як даты: шахова варианта (Los Alamos, Capablanca або Racing Kings)** — `help wanted`, `area:games`
   Потребне дефиниции фіґурох, преміну и правила шаху лєм з датотеки даты. Наведзце жридло правилох.

7. **Конформитетни harness: perft датотеки под `tests/perft/`** — `good first issue`, `tests`
   Мали TSV формат `position<TAB>depth<TAB>count` и тест-ранер, хтори паднє зоз читлїву розлику.

8. **Ґенерични MCTS ґрач (случайни розиґрованя) над `Game`** — `help wanted`, `area:ai`
   RNG зоз seed без вонкашнїх crate за тераз; побиц случайного ґрача ≥ 90 % у крижик-кружику и Connect Four.

9. **Скрита информация и случайносц: seed-мешанє, коцки, часткови погляди** — `help wanted`, `area:rules`
   Розшир trait обачліво (детерминизация). Найперше напиши дизайн-нотату, кôд по рецензиї.

10. **WebAssembly збудова и playground старонка за ґри** — `help wanted`, `area:wasm`
   Збудова `wasm32-unknown-unknown`, статична старонка под `docs/demo/` за ґрање крижик-кружика напроцив MCTS.
