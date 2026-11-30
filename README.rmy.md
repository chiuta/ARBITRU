# ARBITRU — Univerzalno motoris le ramomen sar o khelipen pe tabla, pe kartia, pe kocke thaj phandle, le deklarativo čhib le ramomengi.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versia: 0.1.0-alpha.1 · Ankaj aktualizime: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Stari

Phuranes skeleto (angle-alfa): o butyarno than (workspace) kerel pes thaj o testuria džan ando CI. Sako planuime funkcia si phundrado butyi ando `docs/issues/`.

## Planuimo kotor

- Jekh deklarativo format le ramomengo `.arb` (v0, ramome ando EBNF) thaj jekh parseri le gridakere, hexagonalone thaj grafikone tablenge.
- Kombinuime primitive le dromengere: o parudo (leaper), o dživdo (rider) thaj o prastavno (hopper).
- Khelipena sar datura: anglikani dama, Connect Four, Gomoku thaj jekh šahosko variant (Los Alamos, Capablanca vaj Racing Kings).
- Jekh testosko sistemo le kompatibilnimasko pe perft fajlura thaj jekh generiko khelavno le Monte Carlo rukhesko rodipnasa.
- Garude informacie thaj bakht (miksuimata le semnosa, kocke, kotorutne dikhipena) thaj jekh pagina le khelibnaskeri ando WebAssembly.

Khanči katar kava ni si ankaj kerdo: sako punkto si phundrado butyi ando `docs/issues/`.

## Kerdipen thaj testuime

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Zor

Genen o `CONTRIBUTING.md`, lel jekh butyi le semnosa `good first issue` katar o `docs/issues/` thaj phundravel jekh pull request. Nijekh zor naj but cino: ginavel pes jekh rindo ande tabela, jekh test vaj jekh traducipen.

## Nezavisno kerdipen

Ramome pe lil kola si publika specifikacie thaj siklovne lila; ni jekh kod katar aver džene naj kopirimo (dikh `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Zor

Bi bikinipnaskoro (trade-free): bi dikhipen, bi reklame. Te si tut kerdipe, šaj des zor le autoriske: https://buymeacoffee.com/echo.of.the.strings
