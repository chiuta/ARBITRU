# ARBITRU — ilk on görev

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · **Türkçe** · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Bunları GitHub'da `scripts/create-issues.sh OWNER/REPO` ile oluşturun. Üstlenmek için bir konuya yorum yazın.

1. **`.arb` v0 biçimini (EBNF) `docs/ARB-FORMAT.md` içinde belirtin** — `help wanted`, `docs`, `area:language`
   Başlık (`game`, `board`, `players`), `pieces`, `setup`, `moves`, `end` bölümleri. `parse_header` işlevinin kabul ettiğinden yola çıkın; 3 çalışılmış örnek ekleyin (tic-tac-toe, Connect Four, Gomoku).

2. **Tahta bildirimleri için ayrıştırıcı: ızgara, altıgen, graf** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Türlendirilmiş bir `Board` döndürün; anlamsız girdileri satır numaralarıyla reddedin.

3. **Hareket ilkelleri: leaper, rider, hopper — birleştirilebilir** — `help wanted`, `area:rules`
   Bunları `Board` üzerinde işlevler olarak, küçük tahtalarda birim testlerle uygulayın; oyuna özgü kod olmasın.

4. **Veri olarak oyun: `games/draughts.arb` içinde İngiliz daması** — `help wanted`, `area:games`
   Zorunlu taş alma ve çoklu atlamayı içerir. Uygunluk: yayımlanmış bir kaynaktan perft değerleri (kaynağı belirtin).

5. **Veri olarak oyun: Connect Four ve Gomoku** — `good first issue`, `area:games`
   İki `.arb` dosyası ile perft/sonuç testleri. Birini seçin ve konuda belirtin.

6. **Veri olarak oyun: bir satranç çeşidi (Los Alamos, Capablanca veya Racing Kings)** — `help wanted`, `area:games`
   Taş tanımlarını, terfi ve şah kurallarını yalnızca veri dosyasından almalıdır. Kural kaynağını belirtin.

7. **Uygunluk donanımı: `tests/perft/` altında perft dosyaları** — `good first issue`, `tests`
   Küçük bir TSV biçimi `position<TAB>depth<TAB>count` ve okunabilir bir farkla başarısız olan bir test çalıştırıcısı.

8. **`Game` üzerinde genel MCTS oyuncusu (rastgele oynatmalar)** — `help wanted`, `area:ai`
   Şimdilik harici crate kullanmayan tohumlu RNG; tic-tac-toe ve Connect Four'da rastgele oyuncuyu ≥ %90 oranında yensin.

9. **Gizli bilgi ve şans: tohumlu karıştırmalar, zarlar, kısmi görünümler** — `help wanted`, `area:rules`
   Trait'i dikkatle genişletin (determinizasyon). Önce tasarım notu, gözden geçirmeden sonra kod.

10. **WebAssembly derlemesi ve oyunlar için bir oyun alanı sayfası** — `help wanted`, `area:wasm`
   `wasm32-unknown-unknown` derlemesi, MCTS'ye karşı tic-tac-toe oynamak için `docs/demo/` altında statik sayfa.
