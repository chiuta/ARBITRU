# ARBITRU — Masa, kart, zar ve bulmaca oyunları için bildirimsel bir kural diline sahip evrensel kural motoru.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Sürüm: 0.1.0-alpha.1 · Son güncelleme: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Durum

Erken iskelet (pre-alpha): workspace derleniyor ve testler CI'da geçiyor. Planlanan her özellik, `docs/issues/` içinde açık bir görevdir.

## Planlanan kapsam

- Bildirimsel bir `.arb` kural biçimi (v0, EBNF ile tanımlanmış) ve ızgara, altıgen ve çizge tahtaları için bir ayrıştırıcı.
- Birleştirilebilir hareket ilkelleri: leaper, rider ve hopper.
- Veri olarak oyunlar: İngiliz daması, Connect Four, Gomoku ve bir satranç çeşidi (Los Alamos, Capablanca veya Racing Kings).
- perft dosyalarına dayalı bir uyumluluk test düzeneği ve genel amaçlı bir Monte Carlo ağaç araması oyuncusu.
- Gizli bilgi ve şans (tohumlu karıştırmalar, zarlar, kısmi görünümler) ve bir WebAssembly deneme alanı (playground) sayfası.

Bunların hiçbiri henüz uygulanmadı: her madde, `docs/issues/` içinde açık bir görevdir.

## Derleme ve test

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Katkıda bulunma

`CONTRIBUTING.md` dosyasını okuyun, `docs/issues/` içinden `good first issue` etiketli bir görev seçin ve bir pull request açın. Hiçbir katkı çok küçük değildir: bir tablo satırı, bir test ya da bir çeviri de sayılır.

## Bağımsız uygulama

Herkese açık belirtimlerden ve ders kitaplarından yazılmıştır; üçüncü taraflara ait hiçbir kaynak kod kopyalanmamıştır (bkz. `CLEANROOM.md`).

<!-- fff:quality:start -->
## Kalite ve güvenlik

2026-12-18 tarihinde Rust 1.97.0 (stable) ile yerel olarak denetlendi:

- `cargo fmt --all --check` — geçiyor
- `cargo clippy --workspace --all-targets -- -D warnings` — geçiyor
- `cargo test --workspace` — geçiyor
- `cargo audit` — geçiyor (0 güvenlik açığı), aşağıdaki "Bağımlılık denetimi" bölümüne bakın; Dependabot ayrıca Cargo ve GitHub Actions bağımlılıklarını haftalık olarak izler.

Sayfa kalitesi, 2026-12-18 tarihinde `index.html` üzerinde Lighthouse 12.8.2 ile ölçüldü (mobil emülasyon, kısıtlanmış 4G, sıkıştırmasız yerel sunucu): **Performans 97 · Erişilebilirlik 100 · En iyi uygulamalar 100 · SEO 92**. Başarısız olan tek denetim `robots-txt`: sıkı CSP (`default-src 'none'`, `connect-src` yok) Lighthouse'un `robots.txt` dosyasını indirmesini engelliyor; CSP puanı artırmak için gevşetilmedi. Aynı sayılar uygulamanın "Kalite ve güvenlik" iletişim kutusunda da gösterilir (`index.html?calitate` veya `#calitate`).

Güvenlik açıklarını gizli olarak bildirin, bkz. [SECURITY.tr.md](SECURITY.tr.md).

## Bağımlılık denetimi

2026-12-18 tarihinde `cargo audit` 0.23.0 ile RustSec güvenlik bildirimleri veritabanına karşı denetlendi (1662 bildirim, `advisory-db` commit'i `d1dd20e`):

- `cargo audit -f Cargo.lock` — **0 güvenlik açığı, 0 uyarı** (çıkış kodu 0).
- 2 crate tarandı: workspace'in kendi `arbitru-core` ve `arbitru-cli` crate'leri. `Cargo.lock` crates.io veya git kaynaklı bağımlılık içermiyor; bu yüzden güncellenecek bir şey yoktu (`cargo update` gerekmedi) ve bekleyen büyük bir yükseltme de yok.
- Sonuç yalnızca mevcut `Cargo.lock` için geçerlidir: bir bağımlılık eklendiğinde veya güncellendiğinde `cargo audit -f Cargo.lock` komutunu yeniden çalıştırın.
<!-- fff:quality:end -->

## Lisans

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: izleme yok, reklam yok. Faydalı bulduysanız yazarı destekleyebilirsiniz: https://buymeacoffee.com/echo.of.the.strings
