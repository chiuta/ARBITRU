# ARBITRU — 面向棋盘、纸牌、骰子和益智游戏的通用规则引擎，附带声明式规则语言。

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **中文**

版本：0.1.0-alpha.1 · 最后更新：2026-11-22

🌐 https://arbitru.chiuta.ro

## 状态

早期骨架（pre-alpha）：工作区可以构建，测试在 CI 中通过。每项计划中的功能都是 `docs/issues/` 中的一个未完成任务。

## 计划范围

- 声明式的 `.arb` 规则格式（v0，用 EBNF 描述），以及面向网格棋盘、六边形棋盘和图棋盘的解析器。
- 可组合的移动原语：leaper、rider 和 hopper。
- 以数据表示的游戏：英式跳棋、四子棋、五子棋，以及一种国际象棋变体（Los Alamos、Capablanca 或 Racing Kings）。
- 基于 perft 文件的一致性测试框架，以及通用的蒙特卡洛树搜索玩家。
- 隐藏信息与随机性（带种子的洗牌、骰子、局部视图），以及基于 WebAssembly 的演练场页面。

以上内容目前都尚未实现：每一项都是 `docs/issues/` 中的一个未完成任务。

## 构建与测试

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## 参与贡献

请阅读 `CONTRIBUTING.md`，从 `docs/issues/` 中挑选一个带有 `good first issue` 标签的任务，然后提交 pull request。再小的贡献也有价值：表格中的一行、一个测试或一份翻译都算数。

## 独立实现

根据公开的规范和教科书编写；没有复制任何第三方源代码（参见 `CLEANROOM.md`）。

<!-- fff:quality:start -->
## 质量与安全

2026-12-18 使用 Rust 1.97.0（stable）在本地检查：

- `cargo fmt --all --check` — 通过
- `cargo clippy --workspace --all-targets -- -D warnings` — 通过
- `cargo test --workspace` — 通过
- `cargo audit` — 通过（0 个漏洞），参见下方“依赖项审计”；Dependabot 还会每周监控 Cargo 和 GitHub Actions 的依赖项。

页面质量：2026-12-18 使用 Lighthouse 12.8.2 对 `index.html` 进行测量（移动设备模拟、4G 限速、未启用压缩的本地服务器）：**性能 97 · 无障碍 100 · 最佳实践 100 · SEO 92**。唯一未通过的审计项是 `robots-txt`：严格的 CSP（`default-src 'none'`，无 `connect-src`）使 Lighthouse 无法下载 `robots.txt`；为了提高分数并未放宽 CSP。应用的“质量与安全”对话框（`index.html?calitate` 或 `#calitate`）中显示的也是同样的数字。

请私下报告漏洞，参见 [SECURITY.zh.md](SECURITY.zh.md)。

## 依赖项审计

2026-12-18 使用 `cargo audit` 0.23.0 对照 RustSec 公告数据库（1662 条公告，`advisory-db` 提交 `d1dd20e`）检查：

- `cargo audit -f Cargo.lock` — **0 个漏洞，0 个警告**（退出码 0）。
- 共扫描 2 个 crate：工作区自身的 `arbitru-core` 和 `arbitru-cli`。`Cargo.lock` 不包含来自 crates.io 或 git 的依赖项，因此没有需要更新的内容（无需运行 `cargo update`），也没有待处理的大版本升级。
- 该结果仅适用于当前的 `Cargo.lock`：每当添加或更新依赖项时，请重新运行 `cargo audit -f Cargo.lock`。
<!-- fff:quality:end -->

## 许可证

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## 支持

Trade-free：无跟踪，无广告。如果它对您有用，可以支持作者：https://buymeacoffee.com/echo.of.the.strings
