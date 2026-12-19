# ARBITRU — Համընդհանուր կանոնների շարժիչ սեղանի խաղերի, թղթախաղերի, զառախաղերի և գլուխկոտրուկների համար՝ կանոնների հայտարարողական լեզվով։

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · **Հայերեն** · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Տարբերակ՝ 0.1.0-alpha.1 · Վերջին թարմացում՝ 2026-11-22

🌐 https://arbitru.chiuta.ro

## Կարգավիճակ

Վաղ կմախք (pre-alpha). workspace-ը կառուցվում է, և թեստերն անցնում են CI-ում։ Յուրաքանչյուր նախատեսված հնարավորություն բաց խնդիր է `docs/issues/`-ում։

## Նախատեսվող շրջանակ

- Հայտարարողական `.arb` կանոնների ձևաչափ (v0, նկարագրված է EBNF-ով) և վերլուծիչ ցանցային, վեցանկյուն և գրաֆային տախտակների համար։
- Համադրելի շարժման պրիմիտիվներ՝ leaper, rider և hopper։
- Խաղերը՝ որպես տվյալներ. անգլիական շաշկի, «Չորսը մեկ շարքում», Գոմոկու և շախմատի տարբերակ (Los Alamos, Capablanca կամ Racing Kings)։
- Համապատասխանության ստուգման հենակետ՝ հիմնված perft ֆայլերի վրա, և Մոնտե Կառլոյի ծառի որոնման վրա հիմնված համընդհանուր խաղացող։
- Թաքնված տեղեկատվություն և պատահականություն (seed-ով խառնումներ, զառեր, մասնակի տեսքեր) և WebAssembly-ով խաղահրապարակի էջ։

Սրանցից ոչինչ դեռ իրականացված չէ. յուրաքանչյուր կետ բաց խնդիր է `docs/issues/`-ում։

## Կառուցում և թեստավորում

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Մասնակցություն

Կարդացեք `CONTRIBUTING.md`-ը, `docs/issues/`-ից ընտրեք `good first issue` պիտակով խնդիր և բացեք pull request։ Ոչ մի ներդրում շատ փոքր չէ. աղյուսակի տողը, թեստը կամ թարգմանությունը նույնպես հաշվվում են։

## Անկախ իրականացում

Գրվել է հանրային տեխնիկական բնութագրերի և դասագրքերի հիման վրա. երրորդ կողմի ելակետային կոդ չի պատճենվել (տե՛ս `CLEANROOM.md`)։

<!-- fff:quality:start -->
## Որակ և անվտանգություն

Տեղում ստուգվել է 2026-12-18-ին Rust 1.97.0-ով (stable)՝

- `cargo fmt --all --check` — անցնում է
- `cargo clippy --workspace --all-targets -- -D warnings` — անցնում է
- `cargo test --workspace` — անցնում է
- `cargo audit` — անցնում է (0 խոցելիություն), տե՛ս ստորև «Կախվածությունների աուդիտ»-ը. Dependabot-ը նաև շաբաթական ստուգում է Cargo-ի և GitHub Actions-ի կախվածությունները։

Էջի որակը, չափված Lighthouse 12.8.2-ով `index.html`-ի վրա 2026-12-18-ին (բջջային սարքի էմուլյացիա, սահմանափակված 4G, առանց սեղմման տեղական սերվեր). **Կատարողականություն 97 · Մատչելիություն 100 · Լավագույն գործելակերպեր 100 · SEO 92**։ Միակ չանցած աուդիտը `robots-txt`-ն է. խիստ CSP-ն (`default-src 'none'`, առանց `connect-src`-ի) թույլ չի տալիս Lighthouse-ին ներբեռնել `robots.txt`-ը. CSP-ն չի մեղմացվել գնահատականը բարելավելու համար։ Նույն թվերը ցուցադրվում են հավելվածի «Որակ և անվտանգություն» երկխոսության մեջ (`index.html?calitate` կամ `#calitate`)։

Խոցելիությունների մասին հաղորդեք գաղտնի, տե՛ս [SECURITY.hy.md](SECURITY.hy.md)։

## Կախվածությունների աուդիտ

Ստուգվել է 2026-12-18-ին `cargo audit` 0.23.0-ով RustSec-ի խորհրդատվությունների շտեմարանի հիման վրա (1662 խորհրդատվություն, `advisory-db`-ի `d1dd20e` commit-ը)՝

- `cargo audit -f Cargo.lock` — **0 խոցելիություն, 0 նախազգուշացում** (ելքի կոդ 0)։
- Սկանավորվել է 2 crate. workspace-ի սեփական `arbitru-core`-ը և `arbitru-cli`-ը։ `Cargo.lock`-ը չի պարունակում crates.io-ի կամ git-ի կախվածություններ, ուստի թարմացնելու բան չկար (`cargo update` պետք չեղավ), և ոչ մի խոշոր թարմացում սպասվում չէ։
- Արդյունքը վերաբերում է միայն ընթացիկ `Cargo.lock`-ին. նորից գործարկեք `cargo audit -f Cargo.lock`-ը ամեն անգամ, երբ կախվածություն է ավելացվում կամ թարմացվում։
<!-- fff:quality:end -->

## Լիցենզիա

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Աջակցություն

Trade-free. առանց հետևելու և գովազդի։ Եթե օգտակար է, կարող եք աջակցել հեղինակին՝ https://buymeacoffee.com/echo.of.the.strings
