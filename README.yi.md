# ARBITRU — אוניווערסאַלער כּללים-מאָטאָר פֿאַר ברעט-, קאַרטן-, קוביה- און רעטעניש-שפּילן, מיט אַ דעקלאַראַטיווער כּללים-שפּראַך.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

ווערסיע: 0.1.0-alpha.1 · צולעצט אַפּדעיטעד: 2026-11-22

🌐 https://arbitru.chiuta.ro

## סטאַטוס

פֿרי סקעלעט (פּרע-אַלפֿאַ): דער ארבעטס-פּלאַץ (workspace) בויט זיך און די טעסטן גייען דורך אין CI. יעדער פּלאַנירטער פֿונקציע איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## פּלאַנירטער אומפֿאַנג

- אַ דעקלאַראַטיווער `.arb` כּללים-פֿאָרמאַט (v0, ספּעציפֿיצירט אין EBNF) און אַ פּאַרסער פֿאַר גריד-, העקס- און גראַף-ברעטער.
- קאָמפּאָזירבאַרע באַוועגונג-פּרימיטיוון: שפּרינגער (leaper), רײַטער (rider) און איבערשפּרינגער (hopper).
- שפּילן ווי דאַטן: ענגלישע דאַמע, Connect Four, Gomoku און אַ שאַך-וואַריאַנט (Los Alamos, Capablanca אָדער Racing Kings).
- אַ קאָנפֿאָרמיטעט-טעסט-סיסטעם באַזירט אויף perft טעקעס, און אַ גענעריש שפּילער מיט Monte Carlo בוים-זוך.
- באַהאַלטענע אינפֿאָרמאַציע און צופֿאַל (געזאַמענע מישונגען, קוביות, טיילווײַזע אויסזיכטן) און אַ WebAssembly שפּיל-פּלאַץ זײַט.

קיין איינס פֿון דעם איז נאָך נישט אימפּלעמענטירט: יעדער פּונקט איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## בויען און טעסטירן

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## מיטארבעטן

לייענט `CONTRIBUTING.md`, קלויבט אויס אַן אויפֿגאַבע מיט דער עטיקעט `good first issue` פֿון `docs/issues/` און עפֿנט אַ pull request. קיין בייטראָג איז נישט צו קליין: אַ טאַבעלע-שורה, אַ טעסט אָדער אַן איבערזעצונג צייל טאַקע.

## אומאָפּהענגיקע אימפּלעמענטאַציע

געשריבן לויט עפֿנטלעכע ספּעציפֿיקאַציעס און לערנביכער; קיין קוואַל-קאָד פֿון דריטע זײַטן ווערט נישט קאָפּירט (זעט `CLEANROOM.md`).

## דערלויבעניש

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## שטיצע

טרייד-פֿרײַ (trade-free): קיין נאָכשפּירן, קיין רעקלאַמע. אויב עס איז נוציק, קענט איר שטיצן דעם מחבר: https://buymeacoffee.com/echo.of.the.strings
