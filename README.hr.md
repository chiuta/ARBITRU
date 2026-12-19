# ARBITRU — Univerzalni mehanizam pravila za igre na ploči, kartaške igre, igre s kockicama i slagalice, s deklarativnim jezikom pravila.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Verzija: 0.1.0-alpha.1 · Zadnje ažuriranje: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Stanje

Rani kostur (pre-alpha): workspace se gradi, a testovi u CI-ju prolaze. Svaka planirana značajka otvoren je zadatak u `docs/issues/`.

## Planirani opseg

- Deklarativni format pravila `.arb` (v0, specificiran u EBNF-u) i parser za ploče s mrežom, heksagonalne ploče i ploče u obliku grafa.
- Složivi primitivi kretanja: leaper, rider i hopper.
- Igre kao podaci: engleska dama, „Spoji četiri“, gomoku i šahovska varijanta (Los Alamos, Capablanca ili Racing Kings).
- Okvir za provjeru sukladnosti temeljen na perft datotekama i generički igrač temeljen na pretraživanju stabla Monte Carlo.
- Skrivene informacije i slučajnost (miješanje sa seedom, kockice, djelomični prikazi) i stranica-igralište na WebAssemblyju.

Ništa od toga još nije implementirano: svaka je stavka otvoren zadatak u `docs/issues/`.

## Gradnja i testiranje

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Kako doprinijeti

Pročitajte `CONTRIBUTING.md`, odaberite zadatak s oznakom `good first issue` iz `docs/issues/` i otvorite pull request. Nijedan doprinos nije premalen: redak u tablici, test ili prijevod također se računa.

## Neovisna implementacija

Napisano na temelju javnih specifikacija i udžbenika; nije kopiran nikakav tuđi izvorni kôd (vidi `CLEANROOM.md`).

<!-- fff:quality:start -->
## Kvaliteta i sigurnost

Provjereno lokalno 2026-12-18 s Rustom 1.97.0 (stable):

- `cargo fmt --all --check` — prolazi
- `cargo clippy --workspace --all-targets -- -D warnings` — prolazi
- `cargo test --workspace` — prolazi
- `cargo audit` — prolazi (0 ranjivosti), vidi „Revizija ovisnosti“ u nastavku; Dependabot također tjedno prati ovisnosti za Cargo i GitHub Actions.

Kvaliteta stranice, izmjerena alatom Lighthouse 12.8.2 na `index.html` 2026-12-18 (emulacija mobilnog uređaja, ograničeni 4G, lokalni poslužitelj bez kompresije): **Izvedba 97 · Pristupačnost 100 · Najbolje prakse 100 · SEO 92**. Jedina neuspjela provjera je `robots-txt`: stroga CSP (`default-src 'none'`, bez `connect-src`) sprječava Lighthouse da preuzme `robots.txt`; CSP nije ublažena radi poboljšanja ocjene. Isti se brojevi prikazuju u dijalogu „Kvaliteta i sigurnost“ aplikacije (`index.html?calitate` ili `#calitate`).

Ranjivosti prijavljujte privatno, vidi [SECURITY.hr.md](SECURITY.hr.md).

## Revizija ovisnosti

Provjereno 2026-12-18 alatom `cargo audit` 0.23.0 prema bazi sigurnosnih savjeta RustSec (1662 savjeta, commit `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 ranjivosti, 0 upozorenja** (izlazni kôd 0).
- Skenirana su 2 crate-a: vlastiti crate-ovi radnog prostora `arbitru-core` i `arbitru-cli`. `Cargo.lock` ne sadrži ovisnosti s crates.io ni iz gita, pa nije bilo ničega za ažuriranje (`cargo update` nije bio potreban) i nema najavljenog većeg ažuriranja.
- Rezultat se odnosi samo na trenutni `Cargo.lock`: ponovno pokrenite `cargo audit -f Cargo.lock` svaki put kad se doda ili ažurira neka ovisnost.
<!-- fff:quality:end -->

## Licencija

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podrška

Trade-free: bez praćenja i oglasa. Ako je projekt koristan, možete podržati autora: https://buymeacoffee.com/echo.of.the.strings
