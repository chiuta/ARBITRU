# ARBITRU — די ערשטע צען אויפֿגאַבעס

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · **ייִדיש** · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

שאַפֿט זיי אין GitHub מיט `scripts/create-issues.sh OWNER/REPO`. שרײַבט אַ קאָמענטאַר אין אַן issue כּדי עס צו נעמען.

1. **שפּעציפֿיצירט דעם `.arb` v0־פֿאָרמאַט (EBNF) אין `docs/ARB-FORMAT.md`** — `help wanted`, `docs`, `area:language`
   קאָפּשורה (`game`, `board`, `players`), און די אָפּטיילונגען `pieces`, `setup`, `moves`, `end`. הייבט אָן פֿון דעם וואָס `parse_header` נעמט אָן; לייגט צו 3 אויסגעאַרבעטע ביישפּילן (tic-tac-toe, Connect Four, Gomoku).

2. **פּאַרסער פֿאַר ברעט־דעקלאַראַציעס: גריד, העקס, גראַף** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. גיט צוריק אַ טיפּירטן `Board`; פֿאַרווערפֿט אומזין מיט שורה־נומערן.

3. **באַוועגונג־פּרימיטיוון: leaper, rider, hopper — קאָמפּאָנירבאַר** — `help wanted`, `area:rules`
   אימפּלעמענטירט זיי ווי פֿונקציעס איבער `Board` מיט אַפּטיילונג־טעסטן אויף קליינע ברעטער; קיין שפּיל־ספּעציפֿישער קאָד.

4. **שפּיל ווי דאַטן: ענגלישע שאַשקעס אין `games/draughts.arb`** — `help wanted`, `area:games`
   מיט פּאָפֿליכטיקן שלאָג און מולטי־שפּרינג. קאָנפֿאָרמיטעט: perft־ווערטן פֿון אַ פּובליקירטער קוואַל (ציטירט זי).

5. **שפּיל ווי דאַטן: Connect Four און Gomoku** — `good first issue`, `area:games`
   צוויי `.arb`־טעקעס פּלוס perft־/רעזולטאַט־טעסטן. קלײַבט אויס איינעם, זאָגט עס אין דעם issue.

6. **שפּיל ווי דאַטן: אַ שאָך־וואַריאַנט (Los Alamos, Capablanca אָדער Racing Kings)** — `help wanted`, `area:games`
   דאַרף שטיק־דעפֿיניציעס, פּראָמאָציע און שאַך־כּללים נאָר פֿון דער דאַטן־טעקע. ציטירט די קוואַל פֿון די כּללים.

7. **קאָנפֿאָרמיטעט־האַרנעס: perft־טעקעס אונטער `tests/perft/`** — `good first issue`, `tests`
   אַ קליינטשיקער TSV־פֿאָרמאַט `position<TAB>depth<TAB>count` און אַ טעסט־לויפֿער וואָס פֿאַלט דורך מיט אַ לייענבאַרן diff.

8. **גענערישער MCTS־שפּילער (טראַפֿלעכע אויסשפּילונגען) איבער `Game`** — `help wanted`, `area:ai`
   RNG מיט seed אָן עקסטערנע crates פֿאַר איצט; באַזיגט אַ טראַפֿלעכן שפּילער ≥ 90% אין tic-tac-toe און Connect Four.

9. **פֿאַרבאָרגענע אינפֿאָרמאַציע און צופֿאַל: seeded שאַפֿלען, קוביות, טיילווײַזע זעענישן** — `help wanted`, `area:rules`
   פֿאַרברייטערט דעם trait פֿאָרזיכטיק (דעטערמיניזירונג). ערשט אַ דיזיין־נאָטיץ, דערנאָך קאָד נאָך אַ רעצענזיע.

10. **WebAssembly־בנין און אַ שפּיל־זײַט פֿאַר די שפּילן** — `help wanted`, `area:wasm`
   `wasm32-unknown-unknown`־בנין, סטאַטישע זײַט אונטער `docs/demo/` כּדי צו שפּילן tic-tac-toe קעגן MCTS.
