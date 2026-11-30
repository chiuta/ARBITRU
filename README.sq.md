# ARBITRU — Motor universal rregullash për lojëra me tabelë, letra, zare dhe enigma, me një gjuhë deklarative rregullash.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versioni: 0.1.0-alpha.1 · Përditësuar së fundi: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Gjendja

Skelet i hershëm (para-alfa): hapësira e punës (workspace) ndërtohet dhe testet kalojnë në CI. Çdo veçori e planifikuar është një detyrë e hapur në `docs/issues/`.

## Fusha e planifikuar

- Një format deklarativ rregullash `.arb` (v0, i specifikuar në EBNF) dhe një parser për tabela me rrjetë, gjashtëkëndore dhe grafe.
- Primitiva lëvizjeje të kombinueshme: kërcyesi (leaper), kalorësi (rider) dhe hapërdhënësi (hopper).
- Lojërat si të dhëna: damë angleze, Connect Four, Gomoku dhe një variant shahu (Los Alamos, Capablanca ose Racing Kings).
- Një kornizë përputhshmërie e bazuar në skedarë perft dhe një lojtar i përgjithshëm me kërkim në pemën Monte Carlo.
- Informacion i fshehur dhe rastësi (përzierje me farë, zare, pamje të pjesshme) dhe një faqe loje me WebAssembly.

Asnjë nga këto nuk është implementuar ende: çdo pikë është një detyrë e hapur në `docs/issues/`.

## Ndërtimi dhe testimi

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Kontribut

Lexoni `CONTRIBUTING.md`, zgjidhni një detyrë me etiketën `good first issue` nga `docs/issues/` dhe hapni një pull request. Asnjë kontribut nuk është shumë i vogël: llogaritet një rresht tabele, një test ose një përkthim.

## Implementim i pavarur

Shkruar nga specifikime publike dhe tekste shkollore; nuk kopjohet asnjë kod burimor i palëve të treta (shihni `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Mbështetje

Pa tregti (trade-free): pa gjurmim, pa reklama. Nëse ju vlen, mund ta mbështesni autorin: https://buymeacoffee.com/echo.of.the.strings
