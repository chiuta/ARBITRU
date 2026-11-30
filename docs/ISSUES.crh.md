# ARBITRU — ilk on vazife

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · **Qırımtatarca** · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Olarnı GitHub'da `scripts/create-issues.sh OWNER/REPO` ile yarat. Üstüne aluv içün issue'ğa yorum yaz.

1. **`.arb` v0 formatını (EBNF) `docs/ARB-FORMAT.md` içinde tasvirle** — `help wanted`, `docs`, `area:language`
   Başlıq (`game`, `board`, `players`), `pieces`, `setup`, `moves`, `end` bölükleri. `parse_header` qabul etkeninden başla; 3 işlengen nümune qoş (tic-tac-toe, Connect Four, Gomoku).

2. **Taxta añlatmaları içün parser: grid, hex, graph** — `good first issue`, `area:language`
   `board: grid 8x8`, `board: hex 5`, `board: graph file`. Tipli `Board` qaytar; manasız kirdini satır nomerleri ile ret et.

3. **Areket ibtidaiyleri: leaper, rider, hopper — birleştirilebilir** — `help wanted`, `area:rules`
   Olarnı `Board` üzerinde funktsiyalar olaraq icra et, küçük taxtalarda birim sınavları ile; oyunğa has kod yoq.

4. **Malümat olaraq oyun: İngliz damı `games/draughts.arb` içinde** — `help wanted`, `area:games`
   Mecburiy alıv ve çoqlu sıçrav bar. Uyğunlıq: neşir etilgen çeşmeden perft deñerleri (çeşmeni köster).

5. **Malümat olaraq oyun: Connect Four ve Gomoku** — `good first issue`, `area:games`
   Eki `.arb` dosyesi ve perft/netice sınavları. Birini sayla, issue'da ayt.

6. **Malümat olaraq oyun: şatranç variantı (Los Alamos, Capablanca yaki Racing Kings)** — `help wanted`, `area:games`
   Taş tariflerini, terfi ve şaq qaidelerini yalıñız malümat dosyesinden alması kerek. Qaide çeşmesini köster.

7. **Uyğunlıq harnessı: `tests/perft/` astında perft dosyeleri** — `good first issue`, `tests`
   Kiçik TSV formatı `position<TAB>depth<TAB>count` ve oqulışlı fark ile muvaffaqiyetsiz olğan sınav çalıştırıcısı.

8. **`Game` üzerinde cenerik MCTS oyuncı (tasadüfiy oynaşlar)** — `help wanted`, `area:ai`
   Şimdilik tışqı crate'ler olmadan tohumlı RNG; tic-tac-toe ve Connect Four'da tasadüfiy oyuncını ≥ 90% yeñ.

9. **Gizli malümat ve tasadüf: tohumlı qarıştırmalar, zarlar, qısmiy körünişler** — `help wanted`, `area:rules`
   Trait'ni ihtiyatlı genişlet (determinizatsiya). Evel dizayn notı, kodnı tekşerüvden soñ.

10. **Oyunlar içün WebAssembly yığımı ve oyun meydançığı saifesi** — `help wanted`, `area:wasm`
   `wasm32-unknown-unknown` yığımı, tic-tac-toe'nı MCTS'ke qarşı oynamaq içün `docs/demo/` astında statik saife.
