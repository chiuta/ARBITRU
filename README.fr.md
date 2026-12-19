# ARBITRU — Moteur de règles universel pour jeux de plateau, de cartes, de dés et puzzles, avec un langage de règles déclaratif.

[English](README.md) · [Română](README.ro.md) · **Français** · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Version : 0.1.0-alpha.1 · Dernière mise à jour : 2026-11-22

🌐 https://arbitru.chiuta.ro

## État

Squelette précoce (pré-alpha) : le workspace compile et les tests passent en CI. Chaque fonctionnalité prévue est une tâche ouverte dans `docs/issues/`.

## Périmètre prévu

- Un format de règles déclaratif `.arb` (v0, spécifié en EBNF) et un analyseur pour plateaux en grille, hexagonaux et en graphe.
- Primitives de déplacement composables : sauteur, coureur et hopper.
- Jeux comme données : dames anglaises, Puissance 4, Gomoku et une variante d’échecs (Los Alamos, Capablanca ou Racing Kings).
- Un banc de conformité fondé sur des fichiers perft et un joueur générique par recherche arborescente Monte Carlo.
- Information cachée et hasard (mélanges à graine, dés, vues partielles) et une page de démonstration WebAssembly.

Rien de tout cela n’est encore implémenté : chaque point est une tâche ouverte dans `docs/issues/`.

## Compiler et tester

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Contribuer

Lisez `CONTRIBUTING.md`, choisissez une tâche étiquetée `good first issue` dans `docs/issues/` et ouvrez une pull request. Aucune contribution n'est trop petite : une ligne de table, un test ou une traduction comptent.

## Implémentation indépendante

Écrite à partir de spécifications publiques et de manuels ; aucun code source tiers n'a été copié (voir `CLEANROOM.md`).

<!-- fff:quality:start -->
## Qualité et sécurité

**Lighthouse** (2026-12-18 ; v12.8.2 ; émulation mobile, serveur local sans compression) : performance 97 · accessibilité 100 · bonnes pratiques 100 · SEO 92.

Les scores ont été mesurés sur un serveur local sans compression ; sur d'autres hébergements, les résultats peuvent différer.

**Page qualité en direct :** ajoutez `?calitate` à l'adresse de la page (ou `#calitate` après celle-ci) pour voir les cercles de score, les contrôles de performance mesurés dans votre propre navigateur et les contrôles de sécurité (HTTPS, Content-Security-Policy, cookies, hôtes tiers et plus encore).

- **Content-Security-Policy :** la page déclare une politique stricte pour les scripts, qui n'autorise ni `unsafe-inline` ni `unsafe-eval`.
- **Aucune connexion externe déclarée :** la page ne déclare aucun hôte sortant (egress: none).
- **Signalement des vulnérabilités :** voir `SECURITY.md`.
- **Mises à jour des dépendances :** Dependabot est activé (`.github/dependabot.yml`).

Le détail des derniers contrôles (formatage, linting, tests, audit des dépendances) figure dans le README principal.
<!-- fff:quality:end -->

## Licence

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Soutien

Trade-free : ni pistage ni publicité. Si cela vous est utile, vous pouvez soutenir l'auteur : https://buymeacoffee.com/echo.of.the.strings
