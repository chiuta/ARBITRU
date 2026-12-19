# ARBITRU — ボードゲーム、カードゲーム、サイコロゲーム、パズルゲームのための汎用ルールエンジン。宣言型のルール言語を備えています。

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · **日本語** · [한국어](README.ko.md) · [中文](README.zh.md)

バージョン: 0.1.0-alpha.1 · 最終更新: 2026-11-22

🌐 https://arbitru.chiuta.ro

## ステータス

初期段階のスケルトン (pre-alpha) です。ワークスペースはビルドでき、CI でテストが通ります。計画されている機能はすべて、`docs/issues/` にある未解決のタスクです。

## 予定している範囲

- 宣言型の `.arb` ルール形式 (v0、EBNF で仕様化) と、グリッド盤・六角形盤・グラフ盤向けのパーサー。
- 組み合わせ可能な移動プリミティブ: leaper、rider、hopper。
- データとしてのゲーム: イングリッシュ・ドラフツ、コネクトフォー、五目並べ、チェスのバリアント (Los Alamos、Capablanca、Racing Kings のいずれか)。
- perft ファイルに基づく適合性テスト用ハーネスと、モンテカルロ木探索を用いる汎用プレイヤー。
- 隠れた情報と偶然性 (シード付きシャッフル、サイコロ、部分的な視点) と、WebAssembly によるプレイグラウンドページ。

これらはまだ何も実装されていません。各項目は `docs/issues/` にある未解決のタスクです。

## ビルドとテスト

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## 貢献方法

`CONTRIBUTING.md` を読み、`docs/issues/` から `good first issue` ラベルの付いたタスクを選んで、プルリクエストを開いてください。小さすぎる貢献はありません。表の 1 行、テスト、翻訳も貢献に数えられます。

## 独立した実装

公開されている仕様書と教科書をもとに書かれており、第三者のソースコードはコピーしていません (`CLEANROOM.md` を参照)。

<!-- fff:quality:start -->
## 品質とセキュリティ

2026-12-18 に Rust 1.97.0 (stable) でローカル検証しました:

- `cargo fmt --all --check` — 合格
- `cargo clippy --workspace --all-targets -- -D warnings` — 合格
- `cargo test --workspace` — 合格
- `cargo audit` — 合格 (脆弱性 0 件)。下記の「依存関係の監査」を参照してください。Dependabot も Cargo と GitHub Actions の依存関係を毎週監視しています。

ページの品質は、2026-12-18 に `index.html` を Lighthouse 12.8.2 で測定しました (モバイルエミュレーション、4G スロットリング、圧縮なしのローカルサーバー): **パフォーマンス 97 · アクセシビリティ 100 · ベストプラクティス 100 · SEO 92**。不合格だった監査は `robots-txt` のみです。厳格な CSP (`default-src 'none'`、`connect-src` なし) のため、Lighthouse が `robots.txt` を取得できません。スコアを上げるために CSP を緩めることはしていません。同じ数値は、アプリの「品質とセキュリティ」ダイアログ (`index.html?calitate` または `#calitate`) にも表示されます。

脆弱性は非公開で報告してください。[SECURITY.ja.md](SECURITY.ja.md) を参照してください。

## 依存関係の監査

2026-12-18 に `cargo audit` 0.23.0 で RustSec アドバイザリデータベース (1662 件のアドバイザリ、`advisory-db` のコミット `d1dd20e`) に対して確認しました:

- `cargo audit -f Cargo.lock` — **脆弱性 0 件、警告 0 件** (終了コード 0)。
- 2 つのクレートをスキャンしました。ワークスペース自身の `arbitru-core` と `arbitru-cli` です。`Cargo.lock` には crates.io や git の依存関係がないため、更新するものはなく (`cargo update` は不要でした)、保留中のメジャーアップグレードもありません。
- この結果は現在の `Cargo.lock` にのみ当てはまります。依存関係を追加または更新するたびに `cargo audit -f Cargo.lock` を再実行してください。
<!-- fff:quality:end -->

## ライセンス

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## サポート

Trade-free: トラッキングも広告もありません。役に立ったと感じたら、作者を支援できます: https://buymeacoffee.com/echo.of.the.strings
