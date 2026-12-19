# ARBITRU — Uniwersalny silnik reguł do gier planszowych, karcianych, w kości i łamigłówek, z deklaratywnym językiem reguł.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Wersja: 0.1.0-alpha.1 · Ostatnia aktualizacja: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Stan

Wczesny szkielet (pre-alpha): workspace się buduje, a testy w CI przechodzą. Każda planowana funkcja to otwarte zadanie w `docs/issues/`.

## Planowany zakres

- Deklaratywny format reguł `.arb` (v0, opisany w EBNF) i parser dla plansz siatkowych, heksagonalnych i grafowych.
- Składalne prymitywy ruchu: leaper, rider i hopper.
- Gry jako dane: warcaby angielskie, „Cztery w rzędzie”, gomoku i wariant szachów (Los Alamos, Capablanca lub Racing Kings).
- Zestaw testów zgodności oparty na plikach perft oraz generyczny gracz oparty na przeszukiwaniu drzewa Monte Carlo.
- Ukryta informacja i losowość (tasowania z seedem, kości, widoki częściowe) oraz strona-piaskownica (playground) w WebAssembly.

Nic z tego nie jest jeszcze zaimplementowane: każdy punkt to otwarte zadanie w `docs/issues/`.

## Budowanie i testowanie

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Jak współtworzyć

Przeczytaj `CONTRIBUTING.md`, wybierz zadanie z etykietą `good first issue` z `docs/issues/` i otwórz pull request. Żaden wkład nie jest za mały: wiersz tabeli, test czy tłumaczenie — wszystko się liczy.

## Niezależna implementacja

Napisano na podstawie publicznych specyfikacji i podręczników; nie skopiowano żadnego cudzego kodu źródłowego (zob. `CLEANROOM.md`).

<!-- fff:quality:start -->
## Jakość i bezpieczeństwo

Sprawdzono lokalnie 2026-12-18 z Rustem 1.97.0 (stable):

- `cargo fmt --all --check` — przechodzi
- `cargo clippy --workspace --all-targets -- -D warnings` — przechodzi
- `cargo test --workspace` — przechodzi
- `cargo audit` — przechodzi (0 podatności), zob. „Audyt zależności” poniżej; Dependabot co tydzień monitoruje też zależności Cargo i GitHub Actions.

Jakość strony, zmierzona narzędziem Lighthouse 12.8.2 na `index.html` 2026-12-18 (emulacja urządzenia mobilnego, ograniczone 4G, lokalny serwer bez kompresji): **Wydajność 97 · Dostępność 100 · Dobre praktyki 100 · SEO 92**. Jedyny niezaliczony audyt to `robots-txt`: restrykcyjna CSP (`default-src 'none'`, bez `connect-src`) uniemożliwia Lighthouse pobranie `robots.txt`; CSP nie została złagodzona, aby poprawić wynik. Te same liczby widać w oknie dialogowym „Jakość i bezpieczeństwo” aplikacji (`index.html?calitate` lub `#calitate`).

Podatności zgłaszaj prywatnie, zob. [SECURITY.pl.md](SECURITY.pl.md).

## Audyt zależności

Sprawdzono 2026-12-18 narzędziem `cargo audit` 0.23.0 względem bazy zaleceń bezpieczeństwa RustSec (1662 zalecenia, commit `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 podatności, 0 ostrzeżeń** (kod wyjścia 0).
- Przeskanowano 2 crate’y: własne crate’y workspace `arbitru-core` i `arbitru-cli`. `Cargo.lock` nie zawiera zależności z crates.io ani z gita, więc nie było czego aktualizować (`cargo update` nie był potrzebny) i nie oczekuje się większej aktualizacji.
- Wynik dotyczy tylko bieżącego `Cargo.lock`: uruchamiaj `cargo audit -f Cargo.lock` ponownie za każdym razem, gdy zależność zostanie dodana lub zaktualizowana.
<!-- fff:quality:end -->

## Licencja

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Wsparcie

Trade-free: bez śledzenia i reklam. Jeśli projekt jest przydatny, możesz wesprzeć autora: https://buymeacoffee.com/echo.of.the.strings
