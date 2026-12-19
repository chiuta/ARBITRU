# ARBITRU — אוניווערסאַלער כּללים־מאָטאָר פֿאַר ברעט־שפּילן, קאַרטן־שפּילן, װערפּל־שפּילן און פּאַזלען, מיט אַ דעקלאַראַטיווער כּללים־שפּראַך.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

ווערסיע: 0.1.0-alpha.1 · לעצטנס דערהײַנטיקט: 2026-11-22

🌐 https://arbitru.chiuta.ro

## סטאַטוס

פֿרי סקעלעט (pre-alpha): דער workspace בויט זיך אויף און די טעסטן גייען דורך אין CI. יעדע פּלאַנירטע פֿונקציע איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## פּלאַנירטער אומפֿאַנג

- אַ דעקלאַראַטיווער `.arb` פֿאָרמאַט פֿאַר כּללים (v0, באַשריבן אין EBNF) און אַ פּאַרסער פֿאַר ראַשטער־, העקסאַגאָנאַלע און גראַף־ברעטער.
- קאָמפּאָנירבאַרע באַוועגונג־פּרימיטיוון: leaper, rider און hopper.
- שפּילן ווי דאַטן: ענגלישע דאַמע, Connect Four, Gomoku און אַ שאָך־וואַריאַנט (Los Alamos, Capablanca אָדער Racing Kings).
- אַ קאָנפֿאָרמיטעט־טעסט־סיסטעם באַזירט אויף perft־טעקעס און אַן אַלגעמיינער שפּילער מיט Monte Carlo־בוים־זוכעניש.
- באַהאַלטענע אינפֿאָרמאַציע און צופֿאַל (מישונגען מיט seed, װערפּלעך, טיילווײַזע אָנבליקן) און אַ playground־בלאַט אין WebAssembly.

קיינס פֿון דעם איז נאָך נישט אימפּלעמענטירט: יעדער פּונקט איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## בויען און טעסטן

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## ווי צו בײַטראָגן

לייענט `CONTRIBUTING.md`, קלײַבט אויס אַן אויפֿגאַבע מיט דער עטיקעט `good first issue` פֿון `docs/issues/` און עפֿנט אַ pull request. קיין בײַטראָג איז נישט צו קליין: אַ שורה אין אַ טאַבעלע, אַ טעסט אָדער אַן איבערזעצונג צײלט אויך.

## אומאָפּהענגיקע אימפּלעמענטירונג

געשריבן לויט עפֿנטלעכע ספּעציפֿיקאַציעס און לערנביכער; קיין פֿרעמדער קוואַל־קאָד איז נישט קאָפּירט געוואָרן (זעט `CLEANROOM.md`).

<!-- fff:quality:start -->
## קוואַליטעט און זיכערקייט

לאָקאַל קאָנטראָלירט דעם 2026-12-18 מיט Rust 1.97.0 (stable):

- `cargo fmt --all --check` — גייט דורך
- `cargo clippy --workspace --all-targets -- -D warnings` — גייט דורך
- `cargo test --workspace` — גייט דורך
- `cargo audit` — גייט דורך (0 זיכערקייט־חסרונות), זעט „רעוויזיע פֿון אָפּהענגיקייטן“ אונטן; Dependabot קאָנטראָלירט אויך וואָכנטלעך די אָפּהענגיקייטן פֿון Cargo און GitHub Actions.

קוואַליטעט פֿון דער בלאַט, געמאָסטן מיט Lighthouse 12.8.2 אויף `index.html` דעם 2026-12-18 (מאָבילע עמולאַציע, באַגרענעצטע 4G, לאָקאַלער סערווער אָן קאָמפּרעסיע): **פּערפֿאָרמאַנס 97 · צוגענגלעכקייט 100 · בעסטע פּראַקטיקעס 100 · SEO 92**. דער איינציקער דורכגעפֿאַלענער קאָנטראָל איז `robots-txt`: די שטרענגע CSP (`default-src 'none'`, אָן `connect-src`) לאָזט נישט Lighthouse אַראָפּלאָדן `robots.txt`; די CSP איז נישט פֿאַרווײכערט געוואָרן כּדי צו פֿאַרבעסערן דעם רעזולטאַט. די זעלבע צאָלן ווערן געוויזן אין דער דיאַלאָג „קוואַליטעט און זיכערקייט“ פֿון דער אַפּליקאַציע (`index.html?calitate` אָדער `#calitate`).

מעלדט זיכערקייט־חסרונות פּריוואַט, זעט [SECURITY.yi.md](SECURITY.yi.md).

## רעוויזיע פֿון אָפּהענגיקייטן

קאָנטראָלירט דעם 2026-12-18 מיט `cargo audit` 0.23.0 קעגן דער RustSec דאַטנבאַזע פֿון באַריכטן (1662 באַריכטן, `advisory-db` commit `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 זיכערקייט־חסרונות, 0 ווארענונגען** (אויסגאַנג־קאָד 0).
- 2 crates זענען געסקאַנט געוואָרן: די אייגענע crates פֿון דעם workspace `arbitru-core` און `arbitru-cli`. `Cargo.lock` האַלט נישט קיין אָפּהענגיקייטן פֿון crates.io אָדער git, דעריבער איז נישט געווען וואָס צו דערהײַנטיקן (`cargo update` איז נישט נייטיק געווען) און קיין גרויסע דערהײַנטיקונג איז נישט אין דער ריי.
- דער רעזולטאַט גילט נאָר פֿאַר דעם איצטיקן `Cargo.lock`: לויפֿט נאָכאַמאָל `cargo audit -f Cargo.lock` יעדעס מאָל ווען אַן אָפּהענגיקייט ווערט צוגעגעבן אָדער דערהײַנטיקט.
<!-- fff:quality:end -->

## ליצענץ

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## שטיצע

Trade-free: אָן נאָכשפּירן און אָן רעקלאַמעס. אויב דאָס איז נוציק, קענט איר שטיצן דעם מחבר: https://buymeacoffee.com/echo.of.the.strings
