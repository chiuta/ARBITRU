# ARBITRU — pierwsze dziesięć zadań

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · **Polski** · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Utwórz je na GitHubie poleceniem `scripts/create-issues.sh OWNER/REPO`. Aby zająć zadanie, skomentuj zgłoszenie.

1. **Określ format `.arb` v0 (EBNF) w `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   Nagłówek (`game`, `board`, `players`), sekcje `pieces`, `setup`, `moves`, `end`. Zacznij od tego, co przyjmuje `parse_header`; dołącz 3 przykłady (kółko i krzyżyk, Connect Four, Gomoku).

2. **Parser deklaracji planszy: siatka, heksagon, graf** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Zwracaj typowany `Board`; odrzucaj nonsens z numerami linii.

3. **Prymitywy ruchu: skoczek, jeździec, przeskakujący — składalne** — `help wanted`, `area:rules`
   Zaimplementuj je jako funkcje na `Board` z testami jednostkowymi na małych planszach; bez kodu specyficznego dla gier.

4. **Gra jako dane: warcaby angielskie w `games/draughts.arb`** — `help wanted`, `area:games`
   Z obowiązkowym biciem i biciem wielokrotnym. Zgodność: wartości perft z opublikowanego źródła (zacytuj je).

5. **Gra jako dane: Connect Four i Gomoku** — `good first issue`, `area:games`
   Dwa pliki `.arb` plus testy perft/wyniku. Wybierz jedną, napisz o tym w zgłoszeniu.

6. **Gra jako dane: wariant szachów (Los Alamos, Capablanca lub Racing Kings)** — `help wanted`, `area:games`
   Wymaga definicji figur, reguł promocji i szacha wyłącznie z pliku danych. Zacytuj źródło zasad.

7. **Zestaw testów zgodności: pliki perft w `tests/perft/`** — `good first issue`, `tests`
   Maleńki format TSV `position<TAB>depth<TAB>count` i uruchamiacz testów, który kończy się niepowodzeniem z czytelnym diffem.

8. **Ogólny gracz MCTS (losowe rozgrywki) nad `Game`** — `help wanted`, `area:ai`
   Generator liczb losowych z ziarnem bez zewnętrznych crate'ów na razie; pokonuj gracza losowego w ≥ 90% w kółko i krzyżyk oraz Connect Four.

9. **Informacja ukryta i przypadek: tasowania z ziarnem, kości, widoki częściowe** — `help wanted`, `area:rules`
   Ostrożnie rozszerz cechę (determinizacja). Najpierw notatka projektowa, kod po przeglądzie.

10. **Kompilacja do WebAssembly i strona-plac zabaw dla gier** — `help wanted`, `area:wasm`
   Kompilacja `wasm32-unknown-unknown`, statyczna strona w `docs/demo/` do gry w kółko i krzyżyk przeciwko MCTS.
