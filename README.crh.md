# ARBITRU — Tahta, kart, zar oyunları ve bilmeceler içün deklarativ qaide tilli ümumiy qaide motorı.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versiya: 0.1.0-alpha.1 · Soñki yañıruv: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Vaziyet

Erte iskelet (pre-alpha): workspace qurula ve testler CI'de keçe. Er bir planlanğan funktsiya `docs/issues/` içinde açıq vazifedir.

## Planlanğan çerçeve

- Deklarativ `.arb` qaide formatı (v0, EBNF'te tarif etilgen) ve izgara, altıgen ve graf tahtaları içün parser.
- Birleştirilebilir areket primitivleri: leaper, rider ve hopper.
- Malümat kibi oyunlar: inglis damı, Connect Four, Gomoku ve şahmat variantı (Los Alamos, Capablanca yaki Racing Kings).
- perft fayllarına esaslanğan uyğunlıq sınav sistemi ve Monte Carlo ağaç qıdıruvına esaslanğan ümumiy oyuncı.
- Gizli malümat ve tesadüfiylik (seed ile qarıştıruvlar, zarlar, qısmiy körünişler) ve WebAssembly üzerinde oyun meydançığı (playground) saifesi.

Bunlardan hiç biri daa amelge keçirilmegen: er bir nokta `docs/issues/` içinde açıq vazifedir.

## Quruv ve test

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Sehem qoşuv

`CONTRIBUTING.md` faylını oquñız, `docs/issues/` içinden `good first issue` etiketli bir vazife saylañız ve pull request açıñız. Hiç bir sehem pek kiçik degil: tablicada bir satır, bir test yaki bir tercime de sayıla.

## Müstaqil tatbiq

Açıq spesifikatsiyalar ve derslikler esasında yazılğan; üçünci taraflarnıñ hiç bir menba kodu köçürilmegen (bk. `CLEANROOM.md`).

<!-- fff:quality:start -->
## Keyfiyet ve emniyet

2026-12-18 künü Rust 1.97.0 (stable) ile yerinde tekşerildi:

- `cargo fmt --all --check` — keçe
- `cargo clippy --workspace --all-targets -- -D warnings` — keçe
- `cargo test --workspace` — keçe
- `cargo audit` — keçe (0 zaiflik), aşağıda «Bağlılıq auditi»ne baqıñız; Dependabot ayrıca er afta Cargo ve GitHub Actions bağlılıqlarını közete.

Saife keyfiyeti, 2026-12-18 künü `index.html` üzerinde Lighthouse 12.8.2 ile ölçülgen (mobil emulyatsiya, sınırlanğan 4G, sıqıştıruvsız yerli server): **Performans 97 · Kirüv qolaylığı 100 · Eñ yahşı usullar 100 · SEO 92**. Birden-bir muvaffaqiyetsiz audit `robots-txt`dir: qatı CSP (`default-src 'none'`, `connect-src` yoq) Lighthouse'nıñ `robots.txt` faylını yüklemesine meydan bermey; CSP baha yahşılaşsın dep yumuşatılmadı. Şu sayılar ilâvenıñ «Keyfiyet ve emniyet» diyalogında da kösterile (`index.html?calitate` yaki `#calitate`).

Zaifliklerni mahfiy bildiriñiz, bk. [SECURITY.crh.md](SECURITY.crh.md).

## Bağlılıq auditi

2026-12-18 künü `cargo audit` 0.23.0 ile RustSec añlatmalar bazasına qarşı tekşerildi (1662 añlatma, `advisory-db` commit'i `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 zaiflik, 0 ihtar** (çıqış kodu 0).
- 2 crate taranğan: workspace'niñ öz `arbitru-core` ve `arbitru-cli` crate'leri. `Cargo.lock` crates.io yaki git'ten bağlılıqlar saqlamay, onıñ içün yañırtılacaq bir şey yoq edi (`cargo update` kerek olmadı) ve büyük yañıruv kütilmey.
- Netice yalıñız cari `Cargo.lock` içün keçerlidir: bağlılıq ilâve etilgende yaki yañırtılğanda er keste `cargo audit -f Cargo.lock` komandasını yañıdan çalıştırıñız.
<!-- fff:quality:end -->

## Litsenziya

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: közetüv yoq, reklâma yoq. Fayda olsa, müellifni destekley bilesiñiz: https://buymeacoffee.com/echo.of.the.strings
