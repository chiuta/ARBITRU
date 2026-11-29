# Jurnal de modificări

[English](CHANGELOG.md) · **Română** · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Nelansat]

### Modificat
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY și CLEANROOM sunt acum documente complete, într-o singură limbă, în toate cele opt limbi (înainte erau bilingve engleză/română).
- README în engleză, română, franceză, italiană, spaniolă, portugheză, germană și maghiară: secțiune nouă „Domeniu planificat” (derivată din `docs/issues/`) și date ISO.

### Adăugat
- Trei seturi complete de reguli de referință, cu teste: x și 0, `MiniTrick` (joc de cărți simplu, 14.400 de partide verificate cu un script independent) și dame englezești (perft 1–7 coincide cu valorile publicate; adâncimea 8–9 într-un test în modul release). `play_random` (partide aleatoare cu sămânță) și opțiunile CLI `--game`/`play` (`docs/GAMES.md`).
- Schelet de workspace (0.1.0-alpha.1): `arbitru-core` cu un modul de pornire testat, `arbitru-cli`, CI, documente pentru contribuitori și primele zece sarcini (`docs/issues/`).
