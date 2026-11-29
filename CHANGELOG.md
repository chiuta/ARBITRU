# Changelog

**English** · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unreleased]

### Changed
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY and CLEANROOM are now complete, single-language documents in all eight languages (they were bilingual English/Romanian).
- README in English, Romanian, French, Italian, Spanish, Portuguese, German and Hungarian: new “Planned scope” section (derived from `docs/issues/`) and ISO dates.

### Added
- Three complete reference rule sets with tests: tic-tac-toe, `MiniTrick` (simple card game, 14,400 games checked against an independent script) and English draughts (perft 1-7 match published values; depth 8-9 in a release-mode test). `play_random` seeded playouts and CLI `--game`/`play` (`docs/GAMES.md`).
- Workspace skeleton (0.1.0-alpha.1): `arbitru-core` with a tested starting module, `arbitru-cli`, CI, contributor documents and the first ten tasks (`docs/issues/`).
