# Changelog

## 1.0.0 — 2026-12-16

- Hash determinístico de árvore (SHA-256 próprio, só stdlib) com normalização de ordem, timestamps, CRLF e newline final.
- Comparação de builds arquivo a arquivo + detecção de fontes de não-determinismo (ordem, timestamp, CRLF, modo, caminho absoluto, data de compilação).
- Interface prensa tipográfica em 127.0.0.1:7470, CLI (demo/comparar/grafico/serve) e API JSON.
