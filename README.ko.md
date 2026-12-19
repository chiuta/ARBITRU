# ARBITRU — 보드게임, 카드 게임, 주사위 게임, 퍼즐 게임을 위한 범용 규칙 엔진으로, 선언형 규칙 언어를 제공해요.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · **한국어** · [中文](README.zh.md)

버전: 0.1.0-alpha.1 · 마지막 업데이트: 2026-11-22

🌐 https://arbitru.chiuta.ro

## 상태

초기 뼈대 단계(pre-alpha)예요. 워크스페이스가 빌드되고 CI에서 테스트가 통과해요. 계획된 모든 기능은 `docs/issues/`에 열린 작업으로 있어요.

## 계획된 범위

- 선언형 `.arb` 규칙 형식(v0, EBNF로 명세)과 격자, 육각형, 그래프 보드를 위한 파서.
- 조합 가능한 이동 기본 요소: leaper, rider, hopper.
- 데이터로서의 게임: 영국식 체커, 커넥트 포, 오목, 체스 변형(Los Alamos, Capablanca 또는 Racing Kings).
- perft 파일 기반 적합성 테스트 하니스와 범용 몬테카를로 트리 탐색 플레이어.
- 숨겨진 정보와 우연(시드 기반 셔플, 주사위, 부분 시점), 그리고 WebAssembly 플레이그라운드 페이지.

이 중 아직 구현된 것은 없어요. 각 항목은 `docs/issues/`에 열린 작업으로 있어요.

## 빌드와 테스트

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## 기여하기

`CONTRIBUTING.md`를 읽고, `docs/issues/`에서 `good first issue` 라벨이 붙은 작업을 골라 풀 리퀘스트를 열어 주세요. 너무 작은 기여란 없어요. 표의 한 줄, 테스트, 번역도 모두 기여예요.

## 독립 구현

공개된 명세와 교재를 바탕으로 작성했으며, 제3자의 소스 코드는 복사하지 않았어요(`CLEANROOM.md` 참고).

<!-- fff:quality:start -->
## 품질과 보안

2026-12-18에 Rust 1.97.0(stable)으로 로컬에서 확인했어요:

- `cargo fmt --all --check` — 통과
- `cargo clippy --workspace --all-targets -- -D warnings` — 통과
- `cargo test --workspace` — 통과
- `cargo audit` — 통과(취약점 0건), 아래 "의존성 감사"를 참고해 주세요. Dependabot도 Cargo와 GitHub Actions 의존성을 매주 확인해요.

페이지 품질은 2026-12-18에 `index.html`을 Lighthouse 12.8.2로 측정했어요(모바일 에뮬레이션, 4G 스로틀링, 압축 없는 로컬 서버): **성능 97 · 접근성 100 · 권장사항 100 · SEO 92**. 통과하지 못한 감사는 `robots-txt` 하나뿐이에요. 엄격한 CSP(`default-src 'none'`, `connect-src` 없음) 때문에 Lighthouse가 `robots.txt`를 내려받지 못해요. 점수를 높이려고 CSP를 완화하지는 않았어요. 같은 수치가 앱의 "품질과 보안" 대화 상자(`index.html?calitate` 또는 `#calitate`)에도 표시돼요.

취약점은 비공개로 신고해 주세요. [SECURITY.ko.md](SECURITY.ko.md)를 참고해 주세요.

## 의존성 감사

2026-12-18에 `cargo audit` 0.23.0으로 RustSec 어드바이저리 데이터베이스(어드바이저리 1662건, `advisory-db` 커밋 `d1dd20e`)와 대조해 확인했어요:

- `cargo audit -f Cargo.lock` — **취약점 0건, 경고 0건**(종료 코드 0).
- 크레이트 2개를 검사했어요. 워크스페이스 자체의 `arbitru-core`와 `arbitru-cli`예요. `Cargo.lock`에는 crates.io나 git 의존성이 없어서 업데이트할 것이 없었고(`cargo update`는 필요하지 않았어요) 보류 중인 메이저 업그레이드도 없어요.
- 이 결과는 현재의 `Cargo.lock`에만 해당해요. 의존성을 추가하거나 업데이트할 때마다 `cargo audit -f Cargo.lock`을 다시 실행해 주세요.
<!-- fff:quality:end -->

## 라이선스

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## 후원

Trade-free: 추적도 광고도 없어요. 도움이 되었다면 제작자를 후원할 수 있어요: https://buymeacoffee.com/echo.of.the.strings
