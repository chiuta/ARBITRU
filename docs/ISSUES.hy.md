# ARBITRU. առաջին տասը խնդիրները

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · **Հայերեն** · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Ստեղծեք դրանք GitHub-ում `scripts/create-issues.sh OWNER/REPO` հրամանով։ Խնդիրը վերցնելու համար մեկնաբանություն թողեք դրա տակ։

1. **Ճշգրտագրել `.arb` v0 ձևաչափը (EBNF) `docs/ARB-FORMAT.md`-ում** — `help wanted`, `docs`, `area:language`
   Վերնագիր (`game`, `board`, `players`), `pieces`, `setup`, `moves`, `end` բաժիններ։ Սկսել այն բանից, ինչ ընդունում է `parse_header`-ը. ներառել 3 մշակված օրինակ (tic-tac-toe, Connect Four, Gomoku)։

2. **Տախտակի հայտարարությունների վերլուծիչ՝ grid, hex, graph** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`։ Վերադարձնել տիպավորված `Board`. անհեթեթությունը մերժել տողերի համարներով։

3. **Շարժման պրիմիտիվներ՝ leaper, rider, hopper՝ համադրելի** — `help wanted`, `area:rules`
   Իրականացնել դրանք որպես `Board`-ի վրա գործող ֆունկցիաներ՝ միավոր-թեստերով փոքր տախտակների վրա. առանց խաղին հատուկ կոդի։

4. **Խաղը որպես տվյալ՝ անգլիական շաշկի `games/draughts.arb`-ում** — `help wanted`, `area:games`
   Ներառում է պարտադիր վերցնում և բազմաթռիչք։ Համապատասխանություն՝ perft արժեքներ հրապարակված աղբյուրից (նշել այն)։

5. **Խաղը որպես տվյալ՝ Connect Four և Gomoku** — `good first issue`, `area:games`
   Երկու `.arb` ֆայլ՝ perft/արդյունքի թեստերով։ Ընտրեք մեկը և նշեք issue-ում։

6. **Խաղը որպես տվյալ՝ շախմատի տարբերակ (Los Alamos, Capablanca կամ Racing Kings)** — `help wanted`, `area:games`
   Պահանջում է խաղաքարերի սահմանումներ, պրոմոցիայի և շախի կանոններ միայն տվյալների ֆայլից։ Նշել կանոնների աղբյուրը։

7. **Համապատասխանության ստուգիչ՝ perft ֆայլեր `tests/perft/`-ում** — `good first issue`, `tests`
   Փոքր TSV ձևաչափ՝ `position<TAB>depth<TAB>count`, և թեստային կատարիչ, որը ձախողվում է ընթեռնելի տարբերությամբ։

8. **Ընդհանուր MCTS խաղացող (պատահական խաղարկումներ) `Game`-ի վրա** — `help wanted`, `area:ai`
   Seeded RNG առանց արտաքին crate-երի առայժմ. հաղթել պատահական խաղացողին ≥ 90%-ով tic-tac-toe-ում և Connect Four-ում։

9. **Թաքնված տեղեկատվություն և պատահականություն՝ seeded խառնումներ, զառեր, մասնակի տեսարաններ** — `help wanted`, `area:rules`
   Զգուշորեն ընդլայնել trait-ը (դետերմինիզացիա)։ Սկզբում՝ նախագծային գրություն, կոդը՝ վերանայումից հետո։

10. **WebAssembly կառուցում և խաղահրապարակի էջ խաղերի համար** — `help wanted`, `area:wasm`
   `wasm32-unknown-unknown` կառուցում, ստատիկ էջ `docs/demo/`-ում՝ MCTS-ի դեմ tic-tac-toe խաղալու համար։
