# ARBITRU — Universelle Regel-Engine für Brett-, Karten-, Würfel- und Rätselspiele mit deklarativer Regelsprache.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · **Deutsch** · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Version: 0.1.0-alpha.1 · Letzte Aktualisierung: 2026-11-14

🌐 https://arbitru.chiuta.ro

## Status

Frühes Grundgerüst (Pre-Alpha): Das Workspace baut, und die Tests laufen in der CI durch. Jede geplante Funktion ist eine offene Aufgabe in `docs/issues/`.

## Geplanter Umfang

- Ein deklaratives Regelformat `.arb` (v0, in EBNF spezifiziert) und ein Parser für Gitter-, Hex- und Graphbretter.
- Kombinierbare Zugprimitive: Springer, Läufer und Hopper.
- Spiele als Daten: englisches Dame, Vier gewinnt, Gomoku und eine Schachvariante (Los Alamos, Capablanca oder Racing Kings).
- Eine Konformitätsprüfung auf Basis von perft-Dateien und ein generischer Monte-Carlo-Baumsuche-Spieler.
- Verborgene Information und Zufall (Mischen mit Startwert, Würfel, Teilsichten) sowie eine WebAssembly-Spielwiese.

Nichts davon ist bisher umgesetzt: Jeder Punkt ist eine offene Aufgabe in `docs/issues/`.

## Bauen und testen

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Mitmachen

Lies `CONTRIBUTING.md`, wähle in `docs/issues/` eine Aufgabe mit dem Label `good first issue` und öffne einen Pull Request. Kein Beitrag ist zu klein: eine Tabellenzeile, ein Test oder eine Übersetzung zählt.

## Unabhängige Implementierung

Geschrieben nach öffentlichen Spezifikationen und Lehrbüchern; es wurde kein fremder Quellcode kopiert (siehe `CLEANROOM.md`).

<!-- fff:quality:start -->
## Qualität und Sicherheit

**Lighthouse** (2026-12-18; v12.8.2; Mobilgeräte-Emulation, lokaler Server ohne Komprimierung): Leistung 97 · Barrierefreiheit 100 · Best Practices 100 · SEO 92.

Die Werte wurden auf einem lokalen Server ohne Komprimierung gemessen; auf anderen Servern können die Ergebnisse abweichen.

**Live-Qualitätsseite:** Hängen Sie `?calitate` an die Seitenadresse an (oder `#calitate` dahinter), um Score-Ringe, im eigenen Browser gemessene Leistungsprüfungen und Sicherheitsprüfungen (HTTPS, Content-Security-Policy, Cookies, Drittanbieter-Hosts und mehr) zu sehen.

- **Content-Security-Policy:** Die Seite deklariert eine strenge Richtlinie für Skripte, die weder `unsafe-inline` noch `unsafe-eval` erlaubt.
- **Keine externen Verbindungen deklariert:** Die Seite deklariert keine ausgehenden Hosts (egress: none).
- **Schwachstellen melden:** siehe `SECURITY.md`.
- **Abhängigkeits-Updates:** Dependabot ist aktiviert (`.github/dependabot.yml`).

Details zu den letzten Prüfungen (Formatierung, Linting, Tests, Abhängigkeitsprüfung) stehen in der Haupt-README.
<!-- fff:quality:end -->

## Lizenz

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Unterstützung

Trade-free: kein Tracking, keine Werbung. Wenn es dir nützt, kannst du den Autor unterstützen: https://buymeacoffee.com/echo.of.the.strings
