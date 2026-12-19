# ARBITRU — Motor de regras universal para jogos de tabuleiro, cartas, dados e quebra-cabeças, com linguagem de regras declarativa.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · **Português** · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versão: 0.1.0-alpha.1 · Última atualização: 2026-11-22

🌐 https://arbitru.chiuta.ro

## Estado

Esqueleto inicial (pré-alfa): o workspace compila e os testes passam no CI. Cada funcionalidade prevista é uma tarefa aberta em `docs/issues/`.

## Âmbito previsto

- Um formato de regras declarativo `.arb` (v0, especificado em EBNF) e um analisador para tabuleiros de grelha, hexagonais e de grafo.
- Primitivas de movimento combináveis: saltador, corredor e hopper.
- Jogos como dados: damas inglesas, Quatro em Linha, Gomoku e uma variante de xadrez (Los Alamos, Capablanca ou Racing Kings).
- Um banco de conformidade baseado em ficheiros perft e um jogador genérico com pesquisa em árvore Monte Carlo.
- Informação oculta e acaso (baralhamentos com semente, dados, vistas parciais) e uma página de demonstração WebAssembly.

Nada disto está ainda implementado: cada ponto é uma tarefa aberta em `docs/issues/`.

## Compilar e testar

```bash
cargo test --workspace
cargo run -p arbitru-cli -- perft 5
```

## Contribuir

Leia `CONTRIBUTING.md`, escolha uma tarefa com a etiqueta `good first issue` em `docs/issues/` e abra um pull request. Nenhuma contribuição é demasiado pequena: uma linha de tabela, um teste ou uma tradução contam.

## Implementação independente

Escrita a partir de especificações públicas e manuais; não foi copiado código-fonte de terceiros (ver `CLEANROOM.md`).

<!-- fff:quality:start -->
## Qualidade e segurança

**Lighthouse** (2026-12-18; v12.8.2; emulação móvel, servidor local sem compressão): desempenho 97 · acessibilidade 100 · boas práticas 100 · SEO 92.

As pontuações foram medidas num servidor local sem compressão; noutros servidores os resultados podem diferir.

**Página de qualidade em direto:** acrescente `?calitate` ao endereço da página (ou `#calitate` a seguir) para ver os círculos de pontuação, as verificações de desempenho medidas no seu próprio navegador e as verificações de segurança (HTTPS, Content-Security-Policy, cookies, servidores de terceiros e mais).

- **Content-Security-Policy:** a página declara uma política estrita para scripts, que não permite nem `unsafe-inline` nem `unsafe-eval`.
- **Nenhuma ligação externa declarada:** a página não declara nenhum servidor de saída (egress: none).
- **Comunicação de vulnerabilidades:** consulte `SECURITY.md`.
- **Atualizações de dependências:** o Dependabot está ativado (`.github/dependabot.yml`).

Os detalhes das últimas verificações (formatação, linting, testes, auditoria de dependências) estão no README principal.
<!-- fff:quality:end -->

## Licença

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Apoio

Trade-free: sem rastreamento nem publicidade. Se lhe for útil, pode apoiar o autor: https://buymeacoffee.com/echo.of.the.strings
