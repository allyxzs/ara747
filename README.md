# ARA 747 — Build Reprodutível

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo ARA 747">

**Mesmo código, mesmo binário — a prensa tipográfica que imprime cópias idênticas do seu build.**

O ARA 747 calcula um **hash determinístico da árvore de arquivos** de um build (SHA-256 próprio, só stdlib do Rust — zero crates) **normalizando** o que não deveria importar: ordem dos arquivos, timestamps de gravação, finais de linha CRLF/LF e newline final. Comparando dois builds, ele diz se são reproduzíveis, mostra arquivo a arquivo o que é igual/diferente/só existe num lado e **aponta as fontes de não-determinismo**: ordem de `readdir`, timestamp embutido, CRLF, modo/permissão, caminho absoluto da máquina (`/home/…`, `C:\…`) e data de compilação (`__DATE__`, `build_time`). 100% local.

![print da prensa tipográfica](assets/print.png)

## Exemplo real (demo)

`./bin/ara747 demo` compara o mesmo `loja-api` compilado em dois runners fictícios (ordem trocada, timestamps novos, um arquivo em CRLF; referência fixa 2026-12-16):

```text
ARA 747 · Build Reprodutível — impressão de demonstração
Build A: loja-api build A (runner-01) · hash normalizado a6c3894eda36d223…
Build B: loja-api build B (runner-07) · hash normalizado a6c3894eda36d223…
Veredito: reproduzível: mesmo código, mesmo binário (hash normalizado idêntico)
Hash bruto (ordem+timestamp+conteúdo cru): A 266a9dcea738… × B 34013332a207… (diferem — é o ruído que a normalização remove)
  ≡ README.md                    igual      31323f377d46…
  ≡ assets/logo.txt              igual      aca534c7f004…
  ≡ src/main.rs                  igual      69b0506d2182…
  ≡ src/pedidos.rs               igual      5a8fe5145fb1…
Fontes de não-determinismo detectadas (neutralizadas ou a corrigir):
  ⚠ finais de linha CRLF × LF em README.md
  ⚠ ordem dos arquivos difere entre os builds (readdir não é determinístico)
  ⚠ timestamp embutido: README.md foi gravado em 2026-12-16T08:14:32-03:00 num build e 2026-12-16T11:02:10-03:00 no outro
  ⚠ timestamp embutido: assets/logo.txt foi gravado em 2026-12-16T08:14:32-03:00 num build e 2026-12-16T11:02:11-03:00 no outro
  ⚠ timestamp embutido: src/main.rs foi gravado em 2026-12-16T08:14:31-03:00 num build e 2026-12-16T11:02:12-03:00 no outro
  ⚠ timestamp embutido: src/pedidos.rs foi gravado em 2026-12-16T08:14:31-03:00 num build e 2026-12-16T11:02:11-03:00 no outro
E se o conteúdo mudar sem commit? A × C: não reproduzível: o conteúdo normalizado difere entre os builds (hash C 4962ac23a3b9c5e3…)
```

![gráfico da prensa](assets/grafico.svg)

## Como rodar (CLI)

Requer Rust/cargo (só stdlib, nenhuma crate é baixada).

```bash
./bin/ara747 demo                                       # builds fictícios A × B (+ C suspeito)
./bin/ara747 comparar exemplo/build-a.json exemplo/build-b.json
./bin/ara747 comparar a.json b.json --json              # relatório em JSON (CI/scripts)
./bin/ara747 grafico assets/grafico.svg                 # regenera o SVG (determinístico)
./bin/ara747 serve                                      # prensa interativa local
./bin/ara747 --version
```

`comparar` sai com código **2** se os builds não forem reproduzíveis. Formato de cada build: `{"nome":"…","arquivos":[{"nome":"src/main.rs","conteudo":"…","modificado_em":"2026-12-16T08:00:00-03:00","modo":"100644"}]}`.

## Interface web

`./bin/ara747 serve` abre a **prensa tipográfica** em <http://127.0.0.1:7470>: estrutura de madeira com rosca, duas folhas impressas lado a lado com os hashes carimbados em vermelho e a lista de fontes de não-determinismo — mais um editor para comparar dois builds colados em JSON.

API JSON (só localhost):

- `GET /api/health` → `{"ok":true,"agente":"ara747","versao":"1.0.0","porta":7470}`
- `GET /api/demo` → comparação da demo
- `POST /api/comparar` com `{"a":build,"b":build}` → hashes, arquivos e fontes

## Testes

```bash
make test    # cargo test (SHA-256 vetores FIPS, núcleo, JSON, servidor)
make check   # testes + gráfico byte a byte + demo + comparação do exemplo
```

## Privacidade

Tudo roda localmente: sem rede externa, sem CDN, sem telemetria e sem crates. O servidor escuta só em `127.0.0.1:7470` e os seus builds nunca saem da máquina.

## Licença

MIT © 2026 allyxzs. Família ARA 7xx — Engenharia & Qualidade.
